//! 数据库访问层：统一封装 SQLite / MySQL(MariaDB) / PostgreSQL / SQL Server /
//! Redis / MongoDB / ClickHouse / HTTP 类数据源 / ODBC。
//! 所有连接以 `kind://...` 的 URL 形式交给 sqlx，SQLite 走 rusqlite。

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use sqlx::mysql::{MySqlConnectOptions, MySqlPoolOptions};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Column, Executor, Row, TypeInfo};

use crate::models::{DbKind, Protocol, ConnectionConfig, ConnectionRequest};
#[path = "connection_runtime.rs"] pub mod runtime;
#[path = "sqlx_runtime.rs"] mod sqlx_runtime;
#[path = "db_resource.rs"] mod db_resource;
pub use db_resource::{open_prepared, shutdown_db, shutdown_owned, take_with_derived, derive_mysql, derive_pg};
pub struct OpenedConnection { pub db: Db, pub tunnel: Option<crate::ssh_tunnel::SshTunnel> }

/// 一个活跃的数据库连接。
pub enum Db {
    Sqlite(sqlx::SqlitePool),
    Mysql(sqlx::MySqlPool),
    Postgres(sqlx::PgPool),
    /// SQL Server 原生客户端（tiberius）。
    Mssql(crate::mssql::MssqlDb),
    /// Redis 原生客户端（redis-rs）。
    Redis(crate::redis_db::RedisDb),
    /// MongoDB 原生客户端。
    Mongo(crate::mongo_db::MongoDb),
    /// ClickHouse 原生 HTTP 客户端。
    ClickHouse(crate::clickhouse::ClickHouseClient),
    /// HTTP REST 类数据源（检索 / 向量 / 时序 / MQ / 注册配置）。
    Http(crate::http_db::HttpDb),
    /// ODBC 连接（达梦 / Hive / Oracle 等，需安装厂商 ODBC 驱动）。
    Odbc(Arc<crate::odbc_db::OdbcDb>),
}

/// 全局连接池表：connection_id -> Arc<Db>。
///
/// 使用 Arc 是为了让命令可以先把连接克隆出来再释放锁，
/// 这样 await 期间不会持有锁（也不会跨线程持有 guard）。
pub type DbRegistry = parking_lot::RwLock<HashMap<String, Arc<Db>>>;

/// 连接附加参数：`k=v;k=v` 或 `k=v&k=v` 形式。
pub fn extra_params(params: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for pair in params.split(['&', ';']) {
        let pair = pair.trim();
        if pair.is_empty() {
            continue;
        }
        if let Some((k, v)) = pair.split_once('=') {
            let (k, v) = (k.trim().to_string(), v.trim().to_string());
            if !k.is_empty() {
                out.push((k, v));
            }
        }
    }
    out
}

/// 打开 MySQL 连接：显式传递用户名与密码（此前版本密码从未发送，导致所有
/// 需要认证的服务器一律 Access denied）。
async fn open_mysql(req: &ConnectionRequest, timeout: Duration, read_only: bool) -> Result<Db> {
    sqlx_runtime::open_legacy(req, timeout, read_only).await
}

/// 打开 PostgreSQL 连接：显式传递用户名与密码。
async fn open_pg(req: &ConnectionRequest, timeout: Duration, read_only: bool) -> Result<Db> {
    sqlx_runtime::open_legacy(req, timeout, read_only).await
}

/// 由配置生成 SQLite 文件路径。
fn sqlite_file(req: &ConnectionRequest) -> Result<String> {
    if req.file.trim().is_empty() {
        return Err(anyhow!("SQLite 连接必须指定数据库文件"));
    }
    Ok(req.file.clone())
}

/// 打开一个连接（不放入注册表）。
///
/// 按数据源协议族选择驱动：MySQL / PostgreSQL 协议族由 sqlx 驱动；
/// SQL Server / Redis / MongoDB 为原生客户端；ClickHouse 走 HTTP；
/// HTTP REST 类由 http_db 按适配器分发；其余走系统 ODBC。
pub async fn open(req: &ConnectionRequest) -> Result<Db> {
    // Archery 不能通过篡改 params 绕过查询网关、改走自定义 JDBC/ODBC。
    if req.kind.id() == "archery" {
        return Ok(Db::Http(crate::http_db::HttpDb::connect(req.kind.clone(), req).await?));
    }
    // Explicit structured JDBC/ODBC bindings are authoritative and are not SSH key-value parameters.
    // Native SQLx transports retain the tunnel in every physical pool, never in a global keepalive vector.
    let timeout = Duration::from_secs(req.timeout_secs.max(1));
    // A documented custom binding is authoritative, including the generic "odbc"
    // identity which has no product catalog row. Resolve/validate the saved driver
    // before planned-kind rejection; a missing driver or Java failure cannot
    // silently become a native connection. Never feed a validated driver binding to SSH parsing.
    if req.params.trim().starts_with(crate::driver_manager::PARAMS_PREFIX) {
        if let Some(res) = crate::driver_manager::resolve_driver(req)? {
            // DriverResolution has a nonempty URL only for an explicitly saved,
            // fully validated JDBC definition; ODBC resolutions have no URL.
            if !res.url.is_empty() {
                let jdbc = crate::jdbc_db::JdbcDb::connect(req, &res.target, &res.url, &res.driver_class)
                    .await.with_context(|| format!("无法通过 JDBC 连接到 {} 服务器", req.kind.label()))?;
                return Ok(Db::Http(crate::http_db::HttpDb::from_adapter(req, Box::new(jdbc)).await?));
            }
        }
        // A deliberately selected non-JDBC binding must not fall through to SQLx
        // either. Existing product-specific ODBC routes below remain unchanged.
        if req.kind.protocol() != Protocol::Odbc {
            return Err(anyhow!("显式自定义驱动不是 JDBC，拒绝切换到原生适配器"));
        }
    }
    if req.kind.is_planned() {
        return Err(anyhow!(
            "{} 的适配器尚未提供（{}）",
            req.kind.label(),
            req.kind
                .meta()
                .map(|m| m.note)
                .unwrap_or("该类型暂未支持")
        ));
    }
    // New driver-free REST defaults retain every explicit legacy JDBC/ODBC binding.
    if matches!(req.kind.id(), "salesforce" | "hbase") {
        if !explicit_legacy_binding(&req.params) {
            return Ok(Db::Http(crate::native_db::connect(req).await?));
        }
        return open_odbc_or_jdbc(req).await;
    }
    match req.kind.protocol() {
        Protocol::Sqlite => {
            let file = sqlite_file(req)?;
            let opts = SqliteConnectOptions::new()
                .filename(&file)
                .create_if_missing(true)
                .busy_timeout(timeout)
                .foreign_keys(true);
            let pool = SqlitePoolOptions::new()
                .max_connections(4)
                .acquire_timeout(timeout)
                .connect_with(opts)
                .await
                .with_context(|| format!("无法打开 SQLite 文件: {}", file))?;
            Ok(Db::Sqlite(pool))
        }
        Protocol::Mysql => open_mysql(req, timeout, false).await,
        Protocol::Postgres => open_pg(req, timeout, false).await,
        Protocol::Mssql => {
            let client = crate::mssql::MssqlDb::connect(req.kind.clone(), req).await?;
            Ok(Db::Mssql(client))
        }
        Protocol::Redis => {
            let client = crate::redis_db::RedisDb::connect(req.kind.clone(), req).await?;
            Ok(Db::Redis(client))
        }
        Protocol::Mongo => {
            let client = crate::mongo_db::MongoDb::connect(req.kind.clone(), req).await?;
            Ok(Db::Mongo(client))
        }
        Protocol::Clickhouse => {
            let client = crate::clickhouse::ClickHouseClient::connect(req)?;
            // 真实建连验证
            client
                .scalar("SELECT 1")
                .await
                .with_context(|| format!("无法连接到 {} 服务器", req.kind.label()))?;
            Ok(Db::ClickHouse(client))
        }
        Protocol::Http => {
            let client = crate::http_db::HttpDb::connect(req.kind.clone(), req).await?;
            Ok(Db::Http(client))
        }
        Protocol::Native => Ok(Db::Http(crate::native_db::connect(req).await?)),
        Protocol::Odbc => open_odbc_or_jdbc(req).await,
    }
}

/// 保存连接的权威策略；连接握手/池等待/SQLite 锁等待与 SQL 执行预算独立。
pub async fn open_saved(req: &ConnectionRequest, read_only: bool, settings: &crate::models::AppSettings) -> Result<Db> {
    db_resource::open_saved_legacy(req, read_only, settings).await
}

pub(crate) fn explicit_legacy_binding(params: &str) -> bool {
    let raw = params.trim();
    raw.starts_with("@navkit-driver:") || raw.starts_with("@navkit-driver-version:")
        || (!raw.starts_with('{') && raw.split(';').any(|part| part.split_once('=').is_some_and(|(key, _)| {
            matches!(key.trim().to_ascii_lowercase().as_str(), "driver" | "dsn")
        })))
}

async fn open_odbc_or_jdbc(req: &ConnectionRequest) -> Result<Db> {
    // Explicit custom bindings or a fully verified product-specific managed JDBC.
    // No generic compatibility guessing and no fallback after a managed failure.
    if let Some(res) = crate::driver_manager::resolve_jdbc_driver(req)? {
        let jdbc = crate::jdbc_db::JdbcDb::connect(req, &res.target, &res.url, &res.driver_class)
            .await.with_context(|| format!("无法通过 JDBC 连接到 {} 服务器", req.kind.label()))?;
        return Ok(Db::Http(crate::http_db::HttpDb::from_adapter(req, Box::new(jdbc)).await?));
    }
    let odb = crate::odbc_db::OdbcDb::connect(req.kind.clone(), req)
        .with_context(|| format!("无法连接到 {} 服务器", req.kind.label()))?;
    Ok(Db::Odbc(Arc::new(odb)))
}

/// 标量解码：文本优先，失败后按有符号整数 → 无符号整数 → 浮点依次回退，
/// 数值统一转成十进制文本，保持“标量对外都是字符串”的契约。
///
/// 各驱动对同一列的声明类型不同（MySQL 的 `COUNT(*)` 是 `BIGINT`，而
/// `query_scalar::<_, Option<String>>` 只接受 VARCHAR 兼容集合），单类型解码
/// 会在换库/换查询时失败。全部回退都失败时返回首次（文本）错误，保留真实原因。
/// 标量解码公共部分：文本 → 有符号整数 → 浮点。
///
/// 各驱动对同一列的声明类型不同（MySQL 的 `COUNT(*)` 是 `BIGINT`，而
/// `query_scalar::<_, Option<String>>` 只接受 VARCHAR 兼容集合），单类型解码
/// 会在换库/换查询时失败。全部回退都失败时返回首次（文本）错误，保留真实原因。
macro_rules! scalar_text_common {
    ($pool:expr, $sql:expr) => {{
        let text = crate::sql_history::query_scalar::<_, Option<String>>($sql)
            .fetch_optional($pool).await;
        match text {
            Ok(value) => Ok(value.flatten()),
            Err(text_error) => {
                let signed = crate::sql_history::query_scalar::<_, Option<i64>>($sql)
                    .fetch_optional($pool).await;
                if let Ok(value) = signed { return Ok(value.flatten().map(|v| v.to_string())); }
                let float = crate::sql_history::query_scalar::<_, Option<f64>>($sql)
                    .fetch_optional($pool).await;
                match float {
                    Ok(value) => Ok(value.flatten().map(|v| v.to_string())),
                    Err(_) => Err(text_error.into()),
                }
            }
        }
    }};
}

/// SQLite / MySQL：额外尝试无符号整数（两后端都实现了 u64 解码）。
macro_rules! scalar_text_unsigned {
    ($pool:expr, $sql:expr) => {{
        let text = crate::sql_history::query_scalar::<_, Option<String>>($sql)
            .fetch_optional($pool).await;
        match text {
            Ok(value) => Ok(value.flatten()),
            Err(text_error) => {
                let unsigned = crate::sql_history::query_scalar::<_, Option<u64>>($sql)
                    .fetch_optional($pool).await;
                if let Ok(value) = unsigned { return Ok(value.flatten().map(|v| v.to_string())); }
                let signed = crate::sql_history::query_scalar::<_, Option<i64>>($sql)
                    .fetch_optional($pool).await;
                if let Ok(value) = signed { return Ok(value.flatten().map(|v| v.to_string())); }
                let float = crate::sql_history::query_scalar::<_, Option<f64>>($sql)
                    .fetch_optional($pool).await;
                match float {
                    Ok(value) => Ok(value.flatten().map(|v| v.to_string())),
                    Err(_) => Err(text_error.into()),
                }
            }
        }
    }};
}

impl Db {
    /// 通用文本行查询（ClickHouse / ODBC / SQL Server 用；sqlx 变体不支持）。
    pub async fn generic_rows(
        &self,
        sql: &str,
    ) -> Result<(Vec<String>, Vec<Vec<Option<String>>>)> {
    let __sql_history_context = crate::sql_history::db_context(self);
    crate::sql_history::scope(__sql_history_context, async {
        match self {
            Db::ClickHouse(c) => {
                let r = c.query_rows(sql).await?;
                Ok((r.columns, r.rows))
            }
            Db::Odbc(o) => {
                let r = o.query_rows(sql).await?;
                Ok((r.columns, r.rows))
            }
            Db::Mssql(c) => {
                let r = c.query_rows(sql).await?;
                Ok((r.columns, r.rows))
            }
            _ => Err(anyhow!("该连接类型不支持通用查询")),
        }
    
    }).await
}

    /// 通用语句执行（ClickHouse / ODBC / SQL Server 用）。
    pub async fn generic_exec(&self, sql: &str) -> Result<u64> {
    let __sql_history_context = crate::sql_history::db_context(self);
    crate::sql_history::scope(__sql_history_context, async {
        match self {
            Db::ClickHouse(c) => c.execute(sql).await,
            Db::Odbc(o) => o.execute(sql).await,
            Db::Mssql(c) => c.execute(sql).await,
            _ => Err(anyhow!("该连接类型不支持通用执行")),
        }
    
    }).await
}

    /// 单值查询（ClickHouse / ODBC / SQL Server 用）。
    pub async fn generic_scalar(&self, sql: &str) -> Result<Option<String>> {
    let __sql_history_context = crate::sql_history::db_context(self);
    crate::sql_history::scope(__sql_history_context, async {
        match self {
            Db::ClickHouse(c) => c.scalar(sql).await,
            Db::Odbc(o) => o.scalar(sql).await,
            Db::Mssql(c) => c.scalar(sql).await,
            _ => Err(anyhow!("该连接类型不支持单值查询")),
        }

    }).await
}

    /// SQL 型连接的标量查询：返回首个单元格文本，空结果返回 `None`。
    ///
    /// 覆盖 SQLite / MySQL / PostgreSQL（sqlx 池）与 ClickHouse / ODBC /
    /// SQL Server（generic 标量）；其它非 SQL 型返回错误，由调用方决定回退。
    ///
    /// 文本优先，但数值列（如 `COUNT(*)` 被 MySQL 报为 `BIGINT`）不能按
    /// `VARCHAR` 解码；sqlx 的类型检查会直接报 mismatched types。因此按
    /// 文本 → 有符号整数 → 无符号整数 → 浮点依次尝试，成功即转成十进制文本，
    /// 保持“标量统一为字符串”的契约。全部失败时返回第一次（文本）解码错误，
    /// 不吞掉真实原因。
    pub async fn sql_scalar(&self, sql: &str) -> Result<Option<String>> {
    let __sql_history_context = crate::sql_history::db_context(self);
    crate::sql_history::scope(__sql_history_context, async {
        match self {
            Db::Sqlite(pool) => scalar_text_unsigned!(pool, sql),
            Db::Mysql(pool) => scalar_text_unsigned!(pool, sql),
            Db::Postgres(pool) => scalar_text_common!(pool, sql),
            Db::ClickHouse(_) | Db::Odbc(_) | Db::Mssql(_) => self.generic_scalar(sql).await,
            _ => Err(anyhow!("该连接类型不支持标量查询")),
        }

    }).await
}
}



/// 由已保存的连接配置构造请求。
pub fn request_from_config(cfg: &ConnectionConfig, password: &str) -> ConnectionRequest {
    ConnectionRequest {
        kind: cfg.kind.clone(),
        host: cfg.host.clone(),
        port: cfg.port,
        user: cfg.user.clone(),
        password: password.to_string(),
        database: cfg.database.clone(),
        file: cfg.file.clone(),
        params: cfg.params.clone(),
        timeout_secs: 30,
    }
}

/// 打开并登记一个连接。
pub async fn open_and_register(
    registry: &DbRegistry,
    id: &str,
    req: &ConnectionRequest,
) -> Result<()> {
    let db = open(req).await?;
    registry.write().insert(id.to_string(), Arc::new(db));
    Ok(())
}

/// 关闭并注销一个连接。
pub fn close(registry: &DbRegistry, id: &str) {
    registry.write().remove(id);
}

/// 关闭一个连接及其全部按库派生池（key = `{id}` 或 `{id}@{db}`）。
pub fn close_with_derived(registry: &DbRegistry, id: &str) {
    let prefix = format!("{}@", id);
    registry
        .write()
        .retain(|k, _| !(k == id || k.starts_with(&prefix)));
}

/// 关闭全部连接。
pub fn close_all(registry: &DbRegistry) {
    registry.write().clear();
}

/// 从注册表取出连接的共享引用（克隆后即释放锁）。
pub fn get_db(registry: &DbRegistry, id: &str) -> Result<Arc<Db>> {
    registry
        .read()
        .get(id)
        .cloned()
        .ok_or_else(|| anyhow!("连接未打开或已关闭"))
}

/// 从 sqlx 行中取出所有列的值（按列名通用解码）。
fn row_values(
    db: &Db,
    kind: &DbKind,
    columns: &[sqlx::mysql::MySqlColumn],
    row: &sqlx::mysql::MySqlRow,
) -> Vec<Option<String>> {
    let _ = (db, kind, columns);
    crate::values::my_row_values(row, columns.len())
}

/// 标识符引用（防注入）。
pub fn quote_ident(kind: &DbKind, name: &str) -> String {
    match kind.protocol() {
        crate::models::Protocol::Sqlite | crate::models::Protocol::Postgres => {
            format!("\"{}\"", name.replace('"', "\"\""))
        }
        crate::models::Protocol::Mysql | crate::models::Protocol::Clickhouse => {
            format!("`{}`", name.replace('`', "``"))
        }
        crate::models::Protocol::Mssql => format!("[{}]", name.replace(']', "]]")),
        // Redis / MongoDB / HTTP 类不走 SQL 标识符；ODBC 按方言退化
        crate::models::Protocol::Redis
        | crate::models::Protocol::Mongo
        | crate::models::Protocol::Http | crate::models::Protocol::Native => format!("\"{}\"", name.replace('"', "\"\"")),
        crate::models::Protocol::Odbc => match kind.id() {
            "hive" | "inceptor" | "argodb" => format!("`{}`", name.replace('`', "``")),
            "mysql" => format!("`{}`", name.replace('`', "``")),
            // Oracle/DB2/达梦 等以大写存储未加引号的对象名：同步建表统一大写，
            // 否则小写带引号对象在对象树里不可见。
            "oracle" | "dameng" | "oscar" | "sundb" | "yashandb" | "gbase" | "db2" | "informix" => {
                format!("\"{}\"", name.to_ascii_uppercase().replace('"', "\"\""))
            }
            _ => format!("\"{}\"", name.replace('"', "\"\"")),
        },
    }
}

/// 字符串字面量转义。
pub fn quote_literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

/// 表名全名（schema.table 或 table）。
///
/// SQLite 的文件连接只有一个库（main），且本应用不使用 ATTACH，
/// 因此这里对 SQLite 一律忽略 schema —— 否则 `"demo"."t"` 会报 no such table。
pub fn qualified(kind: &DbKind, schema: &str, table: &str) -> String {
    if kind.protocol() == Protocol::Mssql {
        // Tree labels carry schema/name; schema remains the selected catalog.
        if let Ok(identity) = crate::object_identity::SqlServerObject::parse(schema, table) {
            return identity.qualified(kind);
        }
    }
    if kind.is_sqlite() || schema.is_empty() {
        quote_ident(&kind, table)
    } else {
        format!(
            "{}.{}",
            quote_ident(&kind, schema),
            quote_ident(&kind, table)
        )
    }
}


/// 服务端是否为 TiDB 这类“MySQL 语法兼容、部分功能只做 noop 占位”的方言。
fn mysql_noop_dialect(version: &str, comment: &str) -> bool {
    format!("{version} {comment}").to_ascii_lowercase().contains("tidb")
}

/// TiDB 的只读事务语法只是 noop 兼容占位（默认未开启 `tidb_enable_noop_functions`），
/// `START TRANSACTION READ ONLY` 会返回 1235；该方言必须降级为普通事务。
///
/// 通过服务端版本与版本注释识别，不能用连接配置里的数据库类型：用户可能用 MySQL
/// 协议连接一个 TiDB 端点，二者在 catalog 里都是 mysql 族。
pub fn mysql_read_only_unsupported(version: &str, comment: &str) -> bool {
    mysql_noop_dialect(version, comment)
}

/// TiDB 的 `GET_LOCK`/`RELEASE_LOCK`/`LOCK TABLES` 也只是 noop 兼容功能，
/// 表结构保存依赖这些服务器锁证明并发安全，因此该方言保存必须明确拒绝（读取不受影响）。
pub fn mysql_noop_lock_unsupported(version: &str, comment: &str) -> bool {
    mysql_noop_dialect(version, comment)
}

/// openGauss/GaussDB 的 `pg_database.datcompatibility`：A=Oracle、B=MySQL、PG=PostgreSQL。
/// B/MYSQL 模式下标识符用反引号、`||` 可能被当作逻辑 OR，与 PostgreSQL 语义不同；
/// 按 PG 语义生成并执行的 SQL（引号、拼接）在这类库里会出错，必须先识别再决定是否允许。
pub fn pg_mysql_compat_mode(mode: &str) -> bool {
    matches!(mode.trim().to_ascii_uppercase().as_str(), "B" | "M" | "MYSQL")
}

/// 用列名 + 类型构造 ResultColumn。
fn make_columns(names: &[String], types: &[String]) -> Vec<crate::models::ResultColumn> {
    names
        .iter()
        .zip(types.iter())
        .map(|(n, t)| crate::models::ResultColumn {
            name: n.clone(),
            data_type: t.clone(),
            nullable: true,
            primary_key: false,
            auto_increment: false,
        })
        .collect()
}

/// 空结果集：通过 describe 取列名，保证网格始终有表头。
fn empty_set(names: Vec<String>, types: Vec<String>) -> crate::models::ResultSet {
    crate::models::ResultSet {
        columns: make_columns(&names, &types),
        rows: Vec::new(),
        affected: 0,
        elapsed_ms: 0,
        ok: true,
        message: String::new(),
        has_rows: true,
        primary_keys: Vec::new(),
        total: 0,
    }
}

/// SQLite 空结果集兜底：PRAGMA 无 describe，直接空列。
async fn sqlite_describe(pool: &sqlx::SqlitePool, sql: &str) -> (Vec<String>, Vec<String>) {
    match crate::sql_history::describe(pool,sql).await {
        Ok(d) => (
            d.columns().iter().map(|c| c.name().to_string()).collect(),
            d.columns()
                .iter()
                .map(|c| c.type_info().name().to_string())
                .collect(),
        ),
        Err(_) => (Vec::new(), Vec::new()),
    }
}

async fn mysql_describe(
    conn: &mut sqlx::mysql::MySqlConnection,
    sql: &str,
) -> (Vec<String>, Vec<String>) {
    match crate::sql_history::describe(&mut *conn,sql).await {
        Ok(d) => (
            d.columns().iter().map(|c| c.name().to_string()).collect(),
            d.columns()
                .iter()
                .map(|c| c.type_info().name().to_string())
                .collect(),
        ),
        Err(_) => (Vec::new(), Vec::new()),
    }
}

async fn pg_describe(
    conn: &mut sqlx::postgres::PgConnection,
    sql: &str,
) -> (Vec<String>, Vec<String>) {
    match crate::sql_history::describe(&mut *conn,sql).await {
        Ok(d) => (
            d.columns().iter().map(|c| c.name().to_string()).collect(),
            d.columns()
                .iter()
                .map(|c| c.type_info().name().to_string())
                .collect(),
        ),
        Err(_) => (Vec::new(), Vec::new()),
    }
}
pub async fn execute(
    registry: &DbRegistry,
    id: &str,
    sql: &str,
    kind: DbKind,
) -> Result<crate::models::MultiResult> {
    let start = std::time::Instant::now();
    let db = get_db(registry, id)?;
    let db = db.as_ref();
    let mut sets = Vec::new();
    let mut messages = Vec::new();

    match db {
        Db::Sqlite(pool) => {
            // SQLite: 逐条执行语句，收集结果。
            let mut stmts: Vec<String> = Vec::new();
            for part in split_sqlite(sql) {
                stmts.push(part);
            }
            for stmt in stmts {
                let trimmed = stmt.trim();
                if !is_executable(trimmed) {
                    continue; // 纯注释块不执行（否则 MySQL 报 ER_EMPTY_QUERY）
                }
                if is_query(trimmed) {
                    let rows = crate::sql_history::query(trimmed).fetch_all(pool).await?;
                    let (names, types, out_rows) = if let Some(first) = rows.first() {
                        let cols = first.columns();
                        let names: Vec<String> =
                            cols.iter().map(|c| c.name().to_string()).collect();
                        let types: Vec<String> = cols
                            .iter()
                            .map(|c| c.type_info().name().to_string())
                            .collect();
                        let mut out = Vec::with_capacity(rows.len());
                        for r in &rows {
                            out.push(crate::values::sqlite_row_values(r, names.len()));
                        }
                        (names, types, out)
                    } else {
                        // 0 行结果：describe 取列名，网格仍应有表头。
                        let (n, t) = sqlite_describe(pool, trimmed).await;
                        (n, t, Vec::new())
                    };
                    let n = out_rows.len() as u64;
                    sets.push(crate::models::ResultSet {
                        columns: make_columns(&names, &types),
                        rows: out_rows,
                        affected: 0,
                        elapsed_ms: 0,
                        ok: true,
                        message: String::new(),
                        has_rows: true,
                        primary_keys: Vec::new(),
                        total: n,
                    });
                } else {
                    let res = crate::sql_history::query(trimmed).execute(pool).await?;
                    messages.push(format!("{} 行受影响", res.rows_affected()));
                    sets.push(crate::models::ResultSet {
                        columns: Vec::new(),
                        rows: Vec::new(),
                        affected: res.rows_affected(),
                        elapsed_ms: 0,
                        ok: true,
                        message: String::new(),
                        has_rows: false,
                        primary_keys: Vec::new(),
                        total: 0,
                    });
                }
            }
        }
        Db::Mysql(pool) => {
            let mut conn = pool.acquire().await?;
            for stmt in split_statements(sql) {
                let trimmed = stmt.trim();
                if !is_executable(trimmed) {
                    continue; // 纯注释块不执行（否则 MySQL 报 ER_EMPTY_QUERY）
                }
                if is_query(trimmed) {
                    let rows = crate::sql_history::query(trimmed).fetch_all(&mut *conn).await?;
                    if let Some(first) = rows.first() {
                        let cols = first.columns();
                        let names: Vec<String> = cols
                            .iter()
                            .map(|c| c.name().to_string())
                            .collect();
                        let types: Vec<String> = cols
                            .iter()
                            .map(|c| c.type_info().name().to_string())
                            .collect();
                        let mut out = Vec::with_capacity(rows.len());
                        for r in &rows {
                            out.push(row_values(db, &kind, &cols, r));
                        }
                        let n = out.len() as u64;
                        sets.push(crate::models::ResultSet {
                            columns: make_columns(&names, &types),
                            rows: out,
                            affected: 0,
                            elapsed_ms: 0,
                            ok: true,
                            message: String::new(),
                            has_rows: true,
                            primary_keys: Vec::new(),
                            total: n,
                        });
                    } else {
                        // 0 行结果：describe 取列名，结果页不再凭空消失。
                        let (n, t) = mysql_describe(&mut conn, trimmed).await;
                        sets.push(empty_set(n, t));
                    }
                } else {
                    let res = crate::sql_history::query(trimmed).execute(&mut *conn).await?;
                    messages.push(format!("{} 行受影响", res.rows_affected()));
                    sets.push(crate::models::ResultSet {
                        columns: Vec::new(),
                        rows: Vec::new(),
                        affected: res.rows_affected(),
                        elapsed_ms: 0,
                        ok: true,
                        message: String::new(),
                        has_rows: false,
                        primary_keys: Vec::new(),
                        total: 0,
                    });
                }
            }
        }
        Db::Postgres(pool) => {
            let mut conn = pool.acquire().await?;
            for stmt in split_statements(sql) {
                let trimmed = stmt.trim();
                if !is_executable(trimmed) {
                    continue; // 纯注释块不执行（否则 MySQL 报 ER_EMPTY_QUERY）
                }
                if is_query(trimmed) {
                    let rows = crate::sql_history::query(trimmed).fetch_all(&mut *conn).await?;
                    if let Some(first) = rows.first() {
                        let cols = first.columns();
                        let names: Vec<String> = cols
                            .iter()
                            .map(|c| c.name().to_string())
                            .collect();
                        let types: Vec<String> = cols
                            .iter()
                            .map(|c| c.type_info().name().to_string())
                            .collect();
                        let mut out = Vec::with_capacity(rows.len());
                        for r in &rows {
                            let mut vals: Vec<Option<String>> =
                                crate::values::pg_row_values(r, cols.len());
                            crate::values::pg_resolve_money_values(&mut conn, r, &mut vals).await?;
                            out.push(vals);
                        }
                        let n = out.len() as u64;
                        sets.push(crate::models::ResultSet {
                            columns: make_columns(&names, &types),
                            rows: out,
                            affected: 0,
                            elapsed_ms: 0,
                            ok: true,
                            message: String::new(),
                            has_rows: true,
                            primary_keys: Vec::new(),
                            total: n,
                        });
                    } else {
                        // 0 行结果：describe 取列名，结果页不再凭空消失。
                        let (n, t) = pg_describe(&mut conn, trimmed).await;
                        sets.push(empty_set(n, t));
                    }
                } else {
                    let res = crate::sql_history::query(trimmed).execute(&mut *conn).await?;
                    messages.push(format!("{} 行受影响", res.rows_affected()));
                    sets.push(crate::models::ResultSet {
                        columns: Vec::new(),
                        rows: Vec::new(),
                        affected: res.rows_affected(),
                        elapsed_ms: 0,
                        ok: true,
                        message: String::new(),
                        has_rows: false,
                        primary_keys: Vec::new(),
                        total: 0,
                    });
                }
            }
        }
        // 通用 SQL 数据源：ClickHouse / ODBC / SQL Server 经 generic_* 文本化执行
        Db::Mssql(_) | Db::ClickHouse(_) | Db::Odbc(_) => {
            for stmt in split_statements(sql) {
                let trimmed = stmt.trim();
                if !is_executable(trimmed) {
                    continue;
                }
                if is_query(trimmed) {
                    let (names, rows) = db.generic_rows(trimmed).await?;
                    let n = rows.len() as u64;
                    sets.push(crate::models::ResultSet {
                        columns: names
                            .into_iter()
                            .map(|c| crate::models::ResultColumn {
                                name: c,
                                data_type: String::new(),
                                nullable: true,
                                primary_key: false,
                                auto_increment: false,
                            })
                            .collect(),
                        rows,
                        affected: 0,
                        elapsed_ms: 0,
                        ok: true,
                        message: String::new(),
                        has_rows: true,
                        primary_keys: Vec::new(),
                        total: n,
                    });
                } else {
                    let n = db.generic_exec(trimmed).await?;
                    messages.push(format!("{} 行受影响", n));
                    sets.push(crate::models::ResultSet {
                        columns: Vec::new(),
                        rows: Vec::new(),
                        affected: n,
                        elapsed_ms: 0,
                        ok: true,
                        message: String::new(),
                        has_rows: false,
                        primary_keys: Vec::new(),
                        total: 0,
                    });
                }
            }
        }
        // HTTP REST 类：语句交给适配器执行（ES DSL / Mango / Cypher / SQL 等）
        Db::Http(h) => {
            if h.supports_sql_batch() {
                return h.run_sql_batch(&h.database, sql).await;
            }
            // JSON/DSL/protocol commands are not SQL: do not reinterpret escaped quotes or semicolons.
            let stmts = http_command_statements(h.kind.id(), sql);
            for stmt in stmts {
                let trimmed = stmt.trim();
                if !is_executable(trimmed) {
                    continue;
                }
                let r = h.run(&h.database, "", trimmed).await?;
                let n = r.rows.len() as u64;
                let message = if h.kind.id() == "archery" {
                    "仅展示 Archery 按服务端权限及脱敏配置返回的有限结果；行数不代表全量，各页不是一致性快照。".into()
                } else { String::new() };
                sets.push(crate::models::ResultSet {
                    columns: r
                        .columns
                        .into_iter()
                        .map(|c| crate::models::ResultColumn {
                            name: c,
                            data_type: "string".into(),
                            nullable: true,
                            primary_key: false,
                            auto_increment: false,
                        })
                        .collect(),
                    rows: r.rows,
                    affected: 0,
                    elapsed_ms: 0,
                    ok: true,
                    message,
                    has_rows: true,
                    primary_keys: Vec::new(),
                    total: n,
                });
            }
        }
        // Redis：每条语句为一条命令（如 GET key / KEYS *）
        Db::Redis(r) => {
            for stmt in split_protocol_commands(sql) {
                let trimmed = stmt.trim();
                if !is_executable(trimmed) {
                    continue;
                }
                let rows = r.run_command(r.database, trimmed).await?;
                let n = rows.len() as u64;
                sets.push(crate::models::ResultSet {
                    columns: vec![crate::models::ResultColumn {
                        name: "result".into(),
                        data_type: "string".into(),
                        nullable: true,
                        primary_key: false,
                        auto_increment: false,
                    }],
                    rows,
                    affected: 0,
                    elapsed_ms: 0,
                    ok: true,
                    message: String::new(),
                    has_rows: true,
                    primary_keys: Vec::new(),
                    total: n,
                });
            }
        }
        // MongoDB：`集合 {JSON条件}` 执行 find；`count 集合 {JSON条件}` 计数
        Db::Mongo(m) => {
            if m.database.is_empty() {
                return Err(anyhow!(
                    "MongoDB 需要先在运行条选择数据库才能执行查询"
                ));
            }
            for stmt in split_protocol_commands(sql) {
                let trimmed = stmt.trim();
                if !is_executable(trimmed) {
                    continue;
                }
                let (first, rest) = match trimmed.split_once(char::is_whitespace) {
                    Some((a, b)) => (a, b.trim()),
                    None => (trimmed, ""),
                };
                if first.eq_ignore_ascii_case("count") {
                    let (coll, filter) = mongo_split(rest);
                    let n = m.count(&m.database, &coll, filter).await?;
                    messages.push(format!("{} 条文档", n));
                    sets.push(crate::models::ResultSet {
                        columns: vec![crate::models::ResultColumn {
                            name: "count".into(),
                            data_type: "int".into(),
                            nullable: false,
                            primary_key: false,
                            auto_increment: false,
                        }],
                        rows: vec![vec![Some(n.to_string())]],
                        affected: 0,
                        elapsed_ms: 0,
                        ok: true,
                        message: String::new(),
                        has_rows: true,
                        primary_keys: Vec::new(),
                        total: 1,
                    });
                } else {
                    let (cols, rows) = m.find_docs(&m.database, first, rest, 0, 200).await?;
                    let n = rows.len() as u64;
                    sets.push(crate::models::ResultSet {
                        columns: cols
                            .into_iter()
                            .map(|c| crate::models::ResultColumn {
                                name: c,
                                data_type: "string".into(),
                                nullable: true,
                                primary_key: false,
                                auto_increment: false,
                            })
                            .collect(),
                        rows,
                        affected: 0,
                        elapsed_ms: 0,
                        ok: true,
                        message: String::new(),
                        has_rows: true,
                        primary_keys: Vec::new(),
                        total: n,
                    });
                }
            }
        }
    }

    Ok(crate::models::MultiResult {
        sets,
        messages,
        elapsed_ms: start.elapsed().as_millis() as u64,
        spool_id: None,
    })
}


/// 剥离语句块开头的前导独立注释行（`--` 整行 / `/* ... */` 独立块），
/// 返回剩余 SQL；纯注释返回空串。不碰行内注释与字符串字面量。
pub fn strip_leading_comments(stmt: &str) -> String {
    let mut s = stmt.trim_start();
    loop {
        if s.starts_with("--") {
            s = s.split_once('\n').map(|(_, r)| r.trim_start()).unwrap_or("");
            continue;
        }
        if s.starts_with("/*") {
            match s.find("*/") {
                Some(i) => s = s[i + 2..].trim_start(),
                None => return String::new(),
            }
            continue;
        }
        break;
    }
    s.trim().to_string()
}

/// 判断一段语句剥离注释后是否还有可执行内容。
pub fn is_executable(stmt: &str) -> bool {
    !strip_leading_comments(stmt).is_empty()
}

/// 判断 SQL 是否返回数据。
///
/// 跳过前置空白、行/块注释与若干层括号后再看关键字，
/// 这样 `(SELECT 1)`、`/* 注释 */ SELECT 1` 也能被正确识别为查询。
pub fn is_query(sql: &str) -> bool {
    let mut s = sql.trim_start();
    loop {
        // 空白
        let before = s;
        s = s.trim_start();
        if s.is_empty() {
            return false;
        }
        // 行注释
        if s.starts_with("--") {
            s = s.split_once('\n').map(|(_, rest)| rest).unwrap_or("");
            if before == s {
                return false;
            }
            continue;
        }
        // 块注释
        if s.starts_with("/*") {
            s = match s.find("*/") {
                Some(i) => &s[i + 2..],
                None => "",
            };
            continue;
        }
        // 括号
        if s.starts_with('(') {
            s = &s[1..];
            continue;
        }
        break;
    }
    // 取首词（连续 ASCII 字母）比对关键字，兼容 SELECT*FROM 等紧凑写法。
    let word: String = s
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    matches!(
        word.as_str(),
        "SELECT" | "SHOW" | "DESCRIBE" | "DESC" | "EXPLAIN" | "PRAGMA" | "WITH" | "VALUES"
            | "TABLE" | "CALL"
    )
}

/// Only actual SQL adapters consume SQL statement batches. JSON/DSL text is one command.
fn http_command_statements(kind: &str, command: &str) -> Vec<String> {
    if matches!(kind, "h2" | "druid" | "rqlite" | "cassandra" | "nebulagraph" | "tdengine" | "iotdb" | "influxdb" | "turso" | "d1" | "solr") {
        split_statements(command)
    } else {
        vec![command.to_string()]
    }
}

/// Redis CLI / Mongo JSON use backslash escapes, unlike NO_BACKSLASH_ESCAPES SQL.
/// Split only outside quoted text and balanced JSON; preserve malformed input for real parsers.
fn split_protocol_commands(command: &str) -> Vec<String> {
    let mut statements = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut brackets = Vec::new();
    for ch in command.chars() {
        if let Some(q) = quote {
            current.push(ch);
            if escaped { escaped = false; }
            else if ch == '\\' { escaped = true; }
            else if ch == q { quote = None; }
            continue;
        }
        match ch {
            '\'' | '"' => { quote = Some(ch); current.push(ch); }
            '{' | '[' => { brackets.push(ch); current.push(ch); }
            '}' | ']' => {
                let expected = if ch == '}' { '{' } else { '[' };
                if brackets.last() == Some(&expected) { brackets.pop(); }
                else { brackets.push(ch); } // malformed JSON cannot turn into a second command
                current.push(ch);
            }
            ';' if brackets.is_empty() => {
                if !current.trim().is_empty() { statements.push(std::mem::take(&mut current)); }
            }
            _ => current.push(ch),
        }
    }
    if !current.trim().is_empty() { statements.push(current); }
    statements
}

#[cfg(test)]
#[path = "db_protocol_dispatch_tests.rs"]
mod protocol_dispatch_tests;

#[cfg(test)]
#[path = "db_scalar_decode_tests.rs"]
mod scalar_decode_tests;

#[cfg(test)]
#[path = "mysql_dialect_tests.rs"]
mod mysql_dialect_tests;

#[cfg(test)]
#[path = "pg_dialect_tests.rs"]
mod pg_dialect_tests;

/// 按分号切分 SQL（尊重字符串字面量与注释）。
pub fn split_statements(sql: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_str = false;
    let mut quote = '\0';
    let mut in_line_comment = false;
    let mut in_block_comment = false;
    let mut chars = sql.chars().peekable();
    while let Some(c) = chars.next() {
        if in_line_comment {
            cur.push(c);
            if c == '\n' {
                in_line_comment = false;
            }
            continue;
        }
        if in_block_comment {
            cur.push(c);
            if c == '*' && chars.peek() == Some(&'/') {
                cur.push(chars.next().unwrap());
                in_block_comment = false;
            }
            continue;
        }
        if in_str {
            cur.push(c);
            if c == quote {
                if chars.peek() == Some(&'\'') {
                    cur.push(chars.next().unwrap());
                } else {
                    in_str = false;
                }
            }
            continue;
        }
        match c {
            '\'' | '"' | '`' => {
                in_str = true;
                quote = c;
                cur.push(c);
            }
            '-' if chars.peek() == Some(&'-') => {
                in_line_comment = true;
                cur.push(c);
            }
            '/' if chars.peek() == Some(&'*') => {
                in_block_comment = true;
                cur.push(c);
            }
            ';' => {
                out.push(std::mem::take(&mut cur));
            }
            _ => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

/// SQLite 专用切分（同样尊重引号）。
pub fn split_sqlite(sql: &str) -> Vec<String> {
    split_statements(sql)
}

/// 拆分 Mongo 查询语法 "集合 {JSON 条件}" → (集合名, 条件 JSON)。
fn mongo_split(s: &str) -> (String, &str) {
    match s.find(char::is_whitespace) {
        Some(i) => (s[..i].to_string(), s[i..].trim()),
        None => (s.trim().to_string(), ""),
    }
}

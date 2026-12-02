//! Archery 查询网关。仅通过原生 Django Session 登录；绝不直连 LDAP/数据库。
//! 查询保持一次提交，目录使用固定元数据接口，不提供通用 HTTP 透传。

use std::{collections::BTreeMap, time::Duration};

use anyhow::Result;
use async_trait::async_trait;
use reqwest::{header, Client, Response, Url};
use serde_json::Value;
use tokio::sync::Mutex;

use crate::{
    http_db::{HttpAdapter, HttpExportPage, HttpRows},
    models::ConnectionRequest,
};

const MAX_RESPONSE_BYTES: usize = 8 * 1024 * 1024;
const MAX_SQL_BYTES: usize = 256 * 1024;

fn failure(code: &str, message: &str) -> anyhow::Error {
    crate::error::AppError::coded(code, message).into()
}

/// 有限语法门禁，不证明任意数据库 SELECT 无副作用；权限、审计及脱敏仍由 Archery 管理。
/// 接受单条 SELECT、字面 LIMIT/OFFSET 或 SQL Server TOP；不提供子查询、WITH 或集合运算。
pub(crate) fn validate_sql(sql: &str) -> Result<()> {
    use sqlparser::{
        dialect::GenericDialect,
        tokenizer::{Token, Tokenizer, Whitespace},
    };
    if sql.len() > MAX_SQL_BYTES {
        return Err(sql_denied("SQL 超过 256 KiB 上限"));
    }
    // 不知道下游方言/转义设置，拒绝可能改变字符串边界的反斜线和控制字符。
    if sql.contains('\\')
        || sql
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
    {
        return Err(sql_denied("不支持反斜线转义或控制字符"));
    }
    let dialect = GenericDialect {};
    let tokens = Tokenizer::new(&dialect, sql)
        .tokenize()
        .map_err(|_| sql_denied("SQL 词法解析失败"))?;
    let mut significant = 0;
    let mut semicolons = 0;
    let mut after_limit = false;
    for token in tokens {
        if !matches!(token, Token::Whitespace(_)) {
            if significant == 0
                && !matches!(&token, Token::Word(word) if word.quote_style.is_none() && word.value.eq_ignore_ascii_case("SELECT"))
            {
                return Err(sql_denied("仅支持以 SELECT 开始的单条查询"));
            }
            if after_limit
                && matches!(&token, Token::Word(word) if word.value.eq_ignore_ascii_case("ALL"))
            {
                return Err(sql_denied("LIMIT ALL 不在支持范围；LIMIT 仅接受整数字面值"));
            }
            after_limit = matches!(&token, Token::Word(word) if word.quote_style.is_none() && word.value.eq_ignore_ascii_case("LIMIT"));
            significant += 1;
            if significant > 512 {
                return Err(sql_denied("SQL 词法单元过多"));
            }
            if matches!(token, Token::SemiColon) {
                semicolons += 1;
            }
            if semicolons > 1 {
                return Err(sql_denied("仅允许单条 SELECT 及一个可选结束分号"));
            }
        }
        match token {
            Token::Whitespace(Whitespace::MultiLineComment(text)) => {
                let text = text.trim_start().to_ascii_lowercase();
                if text.starts_with(['!', '+'])
                    || text.starts_with("m!")
                    || text.contains("/*")
                    || text.contains("*/")
                {
                    return Err(sql_denied("不支持执行注释、优化提示或嵌套注释"));
                }
            }
            Token::Whitespace(Whitespace::SingleLineComment { prefix, comment }) => {
                // MySQL 的 -- 注释需要空白；其余形式跨方言含义不同。
                if prefix != "--" || !comment.starts_with(char::is_whitespace) {
                    return Err(sql_denied("仅支持 -- 后带空白的普通行注释"));
                }
            }
            _ => {}
        }
    }
    validate_query(&*pagination::parse(sql)?)
}

fn sql_denied(reason: &str) -> anyhow::Error {
    failure(
        "ARCHERY_READ_ONLY",
        &format!("{reason}；SQL 未发送。仅开放有限 SELECT 语法，服务端仍执行权限与审计规则"),
    )
}

fn safe_ident(ident: &sqlparser::ast::Ident) -> bool {
    !ident.value.is_empty()
        && matches!(ident.quote_style, None | Some('"' | '`' | '['))
        && !ident
            .value
            .chars()
            .any(|c| matches!(c, '@' | '\\') || c.is_control())
        && (ident.quote_style.is_some()
            || ident
                .value
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '$')))
}

fn safe_name(name: &sqlparser::ast::ObjectName) -> bool {
    !name.0.is_empty()
        && name
            .0
            .iter()
            .all(|part| part.as_ident().is_some_and(safe_ident))
}

fn validate_query(query: &sqlparser::ast::Query) -> Result<()> {
    use sqlparser::ast::*;
    if query.with.is_some()
        || !query.locks.is_empty()
        || query.for_clause.is_some()
        || query.settings.is_some()
        || query.format_clause.is_some()
        || !query.pipe_operators.is_empty()
    {
        return Err(sql_denied("不支持 WITH、锁或查询扩展子句"));
    }
    let SetExpr::Select(select) = query.body.as_ref() else {
        return Err(sql_denied("不支持子查询、集合运算或非 SELECT 查询体"));
    };
    pagination::bounds(query)?;
    if let Some(order) = &query.order_by {
        let OrderByKind::Expressions(expressions) = &order.kind else {
            return Err(sql_denied("ORDER BY 仅支持表达式列表"));
        };
        if order.interpolate.is_some() {
            return Err(sql_denied("不支持 ORDER BY INTERPOLATE"));
        }
        for order in expressions {
            if order.with_fill.is_some() {
                return Err(sql_denied("不支持 ORDER BY WITH FILL"));
            }
            if !pagination::null_order(&order.expr) {
                validate_expr(&order.expr, 0)?;
            }
        }
    }
    if !select.optimizer_hints.is_empty()
        || select.select_modifiers.is_some()
        || select.exclude.is_some()
        || select.into.is_some()
        || !select.lateral_views.is_empty()
        || select.prewhere.is_some()
        || !select.connect_by.is_empty()
        || !select.cluster_by.is_empty()
        || !select.distribute_by.is_empty()
        || !select.sort_by.is_empty()
        || !select.named_window.is_empty()
        || select.qualify.is_some()
        || select.value_table_mode.is_some()
        || select.flavor != SelectFlavor::Standard
        || matches!(select.distinct, Some(Distinct::On(_)))
    {
        return Err(sql_denied(
            "不支持 SELECT INTO、提示、窗口或其它 SELECT 扩展子句",
        ));
    }
    if let Some(top) = &select.top {
        if top.percent || top.with_ties || pagination::top_bound(query)?.is_none() {
            return Err(sql_denied(
                "TOP 仅支持非负整数字面值，不支持 PERCENT/WITH TIES",
            ));
        }
        if query.limit_clause.is_some() || query.fetch.is_some() {
            return Err(sql_denied("TOP 不能与 LIMIT/OFFSET/FETCH 混用"));
        }
    }
    for item in &select.projection {
        match item {
            SelectItem::UnnamedExpr(expr) => validate_expr(expr, 0)?,
            SelectItem::ExprWithAlias { expr, alias } if safe_ident(alias) => {
                validate_expr(expr, 0)?
            }
            SelectItem::Wildcard(options) if plain_wildcard(options) => {}
            SelectItem::QualifiedWildcard(
                SelectItemQualifiedWildcardKind::ObjectName(name),
                options,
            ) if safe_name(name) && plain_wildcard(options) => {}
            _ => return Err(sql_denied("不支持此投影或通配符扩展")),
        }
    }
    for table in &select.from {
        validate_table(&table.relation)?;
        for join in &table.joins {
            if join.global {
                return Err(sql_denied("不支持 GLOBAL JOIN"));
            }
            validate_table(&join.relation)?;
            let constraint = match &join.join_operator {
                JoinOperator::Join(c)
                | JoinOperator::Inner(c)
                | JoinOperator::Left(c)
                | JoinOperator::LeftOuter(c)
                | JoinOperator::Right(c)
                | JoinOperator::RightOuter(c)
                | JoinOperator::FullOuter(c)
                | JoinOperator::CrossJoin(c) => c,
                _ => return Err(sql_denied("仅支持普通 INNER/LEFT/RIGHT/FULL/CROSS JOIN")),
            };
            match constraint {
                JoinConstraint::On(expr) => validate_expr(expr, 0)?,
                JoinConstraint::Using(names)
                    if names
                        .iter()
                        .all(|name| name.0.len() == 1 && safe_name(name)) => {}
                JoinConstraint::Natural | JoinConstraint::None => {}
                _ => return Err(sql_denied("JOIN USING 仅接受列名")),
            }
        }
    }
    match &select.group_by {
        GroupByExpr::Expressions(expressions, modifiers) if modifiers.is_empty() => {
            for expr in expressions {
                validate_expr(expr, 0)?;
            }
        }
        _ => return Err(sql_denied("GROUP BY 仅支持普通表达式列表")),
    }
    for expr in [&select.selection, &select.having].into_iter().flatten() {
        validate_expr(expr, 0)?;
    }
    Ok(())
}

fn plain_wildcard(options: &sqlparser::ast::WildcardAdditionalOptions) -> bool {
    options.opt_ilike.is_none()
        && options.opt_exclude.is_none()
        && options.opt_except.is_none()
        && options.opt_replace.is_none()
        && options.opt_rename.is_none()
        && options.opt_alias.is_none()
}

fn validate_table(table: &sqlparser::ast::TableFactor) -> Result<()> {
    use sqlparser::ast::TableFactor;
    match table {
        TableFactor::Table {
            name,
            alias,
            args: None,
            with_hints,
            version: None,
            with_ordinality: false,
            partitions,
            json_path: None,
            sample: None,
            index_hints,
        } if safe_name(name)
            && with_hints.is_empty()
            && partitions.is_empty()
            && index_hints.is_empty()
            && alias
                .as_ref()
                .is_none_or(|a| safe_ident(&a.name) && a.columns.is_empty() && a.at.is_none()) =>
        {
            Ok(())
        }
        _ => Err(sql_denied(
            "FROM/JOIN 仅支持普通命名表；表函数、派生表、提示和外部资源不支持",
        )),
    }
}

fn validate_expr(expr: &sqlparser::ast::Expr, depth: usize) -> Result<()> {
    use sqlparser::ast::{BinaryOperator as B, Expr, UnaryOperator as U, Value as V};
    if depth > 64 {
        return Err(sql_denied("表达式嵌套过深"));
    }
    let next = |expr: &Expr| validate_expr(expr, depth + 1);
    match expr {
        Expr::Subquery(_) if pagination::pagination_constant(expr) => Ok(()),
        Expr::Identifier(ident) if safe_ident(ident) => Ok(()),
        Expr::CompoundIdentifier(parts) if !parts.is_empty() && parts.iter().all(safe_ident) => {
            Ok(())
        }
        Expr::Value(value)
            if matches!(
                &value.value,
                V::Number(_, false)
                    | V::SingleQuotedString(_)
                    | V::NationalStringLiteral(_)
                    | V::Boolean(_)
                    | V::Null
            ) =>
        {
            Ok(())
        }
        Expr::Nested(e)
        | Expr::IsNull(e)
        | Expr::IsNotNull(e)
        | Expr::IsTrue(e)
        | Expr::IsNotTrue(e)
        | Expr::IsFalse(e)
        | Expr::IsNotFalse(e)
        | Expr::IsUnknown(e)
        | Expr::IsNotUnknown(e) => next(e),
        Expr::UnaryOp {
            op: U::Plus | U::Minus | U::Not,
            expr,
        } => next(expr),
        Expr::BinaryOp {
            left,
            op:
                B::Plus
                | B::Minus
                | B::Multiply
                | B::Divide
                | B::Modulo
                | B::Eq
                | B::NotEq
                | B::Gt
                | B::GtEq
                | B::Lt
                | B::LtEq
                | B::And
                | B::Or
                | B::Xor,
            right,
        }
        | Expr::IsDistinctFrom(left, right)
        | Expr::IsNotDistinctFrom(left, right) => {
            next(left)?;
            next(right)
        }
        Expr::Between {
            expr, low, high, ..
        } => {
            next(expr)?;
            next(low)?;
            next(high)
        }
        Expr::InList { expr, list, .. } => {
            next(expr)?;
            for item in list {
                next(item)?;
            }
            Ok(())
        }
        Expr::Like {
            any: false,
            expr,
            pattern,
            escape_char,
            ..
        }
        | Expr::ILike {
            any: false,
            expr,
            pattern,
            escape_char,
            ..
        } if escape_char
            .as_ref()
            .is_none_or(|v| matches!(v.value, V::SingleQuotedString(_))) =>
        {
            next(expr)?;
            next(pattern)
        }
        Expr::Case {
            operand,
            conditions,
            else_result,
            ..
        } => {
            if let Some(e) = operand {
                next(e)?;
            }
            for condition in conditions {
                next(&condition.condition)?;
                next(&condition.result)?;
            }
            if let Some(e) = else_result {
                next(e)?;
            }
            Ok(())
        }
        Expr::Function(function) => validate_function(function, depth + 1),
        _ => Err(sql_denied(
            "表达式不在白名单中；变量、子查询、类型转换、自定义运算符等不支持",
        )),
    }
}

fn validate_function(function: &sqlparser::ast::Function, depth: usize) -> Result<()> {
    use sqlparser::ast::{FunctionArg, FunctionArgExpr, FunctionArguments};
    let name = function.name.0.first().and_then(|part| part.as_ident());
    let Some(name) = name.filter(|name| function.name.0.len() == 1 && name.quote_style.is_none())
    else {
        return Err(sql_denied(
            "函数必须是未限定、未加引号的内置白名单名称；schema 限定和用户函数不支持",
        ));
    };
    let name = name.value.to_ascii_uppercase();
    if !matches!(
        name.as_str(),
        "COUNT"
            | "SUM"
            | "MIN"
            | "MAX"
            | "AVG"
            | "LOWER"
            | "UPPER"
            | "COALESCE"
            | "ROUND"
            | "ABS"
            | "LENGTH"
            | "CHAR_LENGTH"
            | "CONCAT"
            | "NULLIF"
            | "IFNULL"
    ) || function.uses_odbc_syntax
        || !matches!(function.parameters, FunctionArguments::None)
        || function.filter.is_some()
        || function.null_treatment.is_some()
        || function.over.is_some()
        || !function.within_group.is_empty()
    {
        return Err(sql_denied("函数或函数扩展不在内置只读白名单中"));
    }
    let FunctionArguments::List(args) = &function.args else {
        return Err(sql_denied("函数仅支持普通参数列表"));
    };
    let arity_ok = match name.as_str() {
        "COUNT" | "SUM" | "MIN" | "MAX" | "AVG" | "LOWER" | "UPPER" | "ABS" | "LENGTH"
        | "CHAR_LENGTH" => args.args.len() == 1,
        "ROUND" => (1..=2).contains(&args.args.len()),
        "NULLIF" | "IFNULL" => args.args.len() == 2,
        "COALESCE" => args.args.len() >= 2,
        "CONCAT" => !args.args.is_empty(),
        _ => false,
    };
    if !arity_ok
        || !args.clauses.is_empty()
        || args.duplicate_treatment.is_some()
            && !matches!(name.as_str(), "COUNT" | "SUM" | "MIN" | "MAX" | "AVG")
    {
        return Err(sql_denied("函数参数数量或扩展不在支持范围"));
    }
    for arg in &args.args {
        match arg {
            FunctionArg::Unnamed(FunctionArgExpr::Expr(expr)) => validate_expr(expr, depth)?,
            FunctionArg::Unnamed(FunctionArgExpr::Wildcard)
                if name == "COUNT" && args.args.len() == 1 => {}
            _ => return Err(sql_denied("函数仅支持白名单表达式参数，COUNT 可接受 *")),
        }
    }
    Ok(())
}

#[derive(Default)]
struct Session {
    cookies: BTreeMap<String, String>,
    authenticated: bool,
}

pub(crate) struct Archery {
    http: Client,
    base: Url,
    instance: String,
    default_database: String,
    limit: Option<u64>,
    session: Mutex<Session>,
    instance_kind: Mutex<Option<String>>,
}

impl Archery {
    fn options(req: &ConnectionRequest) -> Result<(Url, String, Option<u64>)> {
        if !req.file.is_empty() {
            return Err(failure("ARCHERY_CONFIG", "Archery 不接受数据库文件路径"));
        }
        let raw = req.host.trim();
        if raw.chars().any(|c| c.is_control() || c == '\\') {
            return Err(failure(
                "ARCHERY_CONFIG",
                "Archery URL 不接受控制字符或反斜线",
            ));
        }
        let mut base = Url::parse(raw)
            .map_err(|_| failure("ARCHERY_CONFIG", "host 必须填写完整 Archery HTTPS 根 URL"))?;
        // Url 会把 127.1、十六进制、整数 IP 标准化；必须先核对原始 authority。
        let literal_loopback = raw
            .split_once("://")
            .and_then(|(_, rest)| rest.split(['/', '?', '#']).next())
            .is_some_and(|authority| {
                if let Some(rest) = authority.strip_prefix("[::1]") {
                    return rest.is_empty()
                        || rest.strip_prefix(':').is_some_and(|port| {
                            !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit())
                        });
                }
                let host = authority.split(':').next().unwrap_or("");
                host.parse::<std::net::Ipv4Addr>()
                    .is_ok_and(|ip| ip.is_loopback())
            });
        if !base.username().is_empty()
            || base.password().is_some()
            || base.query().is_some()
            || base.fragment().is_some()
            || !(base.scheme() == "https" || base.scheme() == "http" && literal_loopback)
            || base.host().is_none()
        {
            return Err(failure(
                "ARCHERY_CONFIG",
                "根 URL 必须使用 HTTPS 且不含凭据、查询或片段；HTTP 仅允许字面回环 IP",
            ));
        }
        base.set_path(&format!("{}/", base.path().trim_end_matches('/')));
        let params = crate::tls_options::params::parse(&req.params)
            .map_err(|_| failure("ARCHERY_CONFIG", "Archery 附加参数格式无效"))?;
        let mut instance = None;
        let mut limit = Some(1000);
        let mut seen = std::collections::HashSet::new();
        for (key, value) in params {
            if !seen.insert(key.clone()) {
                return Err(failure("ARCHERY_CONFIG", "Archery 参数重复"));
            }
            match key.as_str() {
                "instance_name"
                    if !value.trim().is_empty()
                        && value.len() <= 256
                        && !value.chars().any(char::is_control) =>
                {
                    instance = Some(value)
                }
                "query_limit" => {
                    limit = if value.trim().eq_ignore_ascii_case("max") {
                        None
                    } else {
                        Some(
                            value
                                .parse::<u64>()
                                .ok()
                                .filter(|n| (1..=10000).contains(n))
                                .ok_or_else(|| {
                                    failure(
                                        "ARCHERY_CONFIG",
                                        "query_limit 必须在 1 到 10000 之间，或 max",
                                    )
                                })?,
                        )
                    }
                }
                _ => {
                    return Err(failure(
                        "ARCHERY_CONFIG",
                        "仅接受非敏感参数 instance_name 和 query_limit",
                    ))
                }
            }
        }
        let instance = instance.ok_or_else(|| {
            failure(
                "ARCHERY_CONFIG",
                "需要非敏感参数 instance_name 绑定一个 Archery 实例",
            )
        })?;
        Ok((base, instance, limit))
    }

    pub(crate) fn validate_config(cfg: &crate::models::ConnectionConfig) -> Result<()> {
        Self::options(&crate::db::request_from_config(cfg, ""))?;
        Ok(())
    }

    pub(crate) async fn connect(req: &ConnectionRequest) -> Result<Self> {
        let (base, instance, limit) = Self::options(req)?;
        if req.user.is_empty() || req.password.is_empty() {
            return Err(failure(
                "ARCHERY_AUTH",
                "需要 LDAP 账号密码，由 Archery 原生登录验证",
            ));
        }
        let adapter = Self {
            http: Client::builder()
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .retry(reqwest::retry::never())
                .timeout(Duration::from_secs(req.timeout_secs.clamp(1, 300)))
                .build()
                .map_err(|_| failure("ARCHERY_NETWORK", "无法创建 Archery HTTPS 客户端"))?,
            base,
            instance,
            default_database: req.database.clone(),
            limit,
            session: Mutex::new(Session::default()),
            instance_kind: Mutex::new(None),
        };
        adapter.login(&req.user, &req.password).await?;
        Ok(adapter)
    }

    // 路径始终由模块内部常量提供；不接受参数或结果中的 URL。
    fn endpoint(&self, path: &str) -> Url {
        self.base.join(path).expect("固定 Archery 路径合法")
    }

    async fn receive(&self, response: Response, session: &mut Session) -> Result<(bool, String)> {
        use futures::StreamExt;
        let status = response.status();
        if status.is_redirection() || status.as_u16() == 401 {
            session.authenticated = false;
            session.cookies.clear();
            return Err(failure(
                "ARCHERY_SESSION_EXPIRED",
                "Archery 会话失效或返回登录跳转；请重新连接，SQL 不会重放",
            ));
        }
        if status.as_u16() == 403 {
            return Err(failure(
                "ARCHERY_PERMISSION_DENIED",
                "Archery 拒绝访问；请检查查询权限和 CSRF 配置",
            ));
        }
        if !status.is_success() {
            return Err(failure(
                "ARCHERY_HTTP",
                "Archery 返回异常 HTTP 状态；服务器响应已隐藏",
            ));
        }
        // 只保存 Django 默认会话与 CSRF cookie，不发送任意上游头。
        for cookie in response.headers().get_all(header::SET_COOKIE) {
            if let Ok(cookie) = cookie.to_str() {
                if let Some((name, value)) = cookie.split(';').next().unwrap_or("").split_once('=')
                {
                    if matches!(name, "csrftoken" | "sessionid") {
                        if value.is_empty()
                            || cookie
                                .split(';')
                                .skip(1)
                                .any(|part| part.trim().eq_ignore_ascii_case("max-age=0"))
                        {
                            session.cookies.remove(name);
                        } else if value.len() <= 4096
                            && value.bytes().all(|b| {
                                b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.')
                            })
                        {
                            session.cookies.insert(name.into(), value.into());
                        }
                    }
                }
            }
        }
        if session.authenticated
            && (!session.cookies.contains_key("sessionid")
                || !session.cookies.contains_key("csrftoken"))
        {
            session.authenticated = false;
            session.cookies.clear();
            return Err(failure(
                "ARCHERY_SESSION_EXPIRED",
                "Archery 已删除会话 cookie；请重新连接，SQL 不会重放",
            ));
        }
        let html = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.to_ascii_lowercase().contains("text/html"));
        let mut stream = response.bytes_stream();
        let mut bytes = Vec::new();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk
                .map_err(|_| failure("ARCHERY_NETWORK", "Archery 响应读取失败；SQL 不会重放"))?;
            if bytes.len().saturating_add(chunk.len()) > MAX_RESPONSE_BYTES {
                return Err(failure(
                    "ARCHERY_RESPONSE_LIMIT",
                    "Archery 单次响应超过 8 MiB 上限；请减少每页条数或选择更少字段（单个大字段也可能超限），SQL 不会自动重放",
                ));
            }
            bytes.extend_from_slice(&chunk);
        }
        let text = String::from_utf8(bytes)
            .map_err(|_| failure("ARCHERY_RESPONSE", "Archery 响应编码不受支持"))?;
        Ok((html, text))
    }

    fn json_response(&self, html: bool, text: &str, session: &mut Session) -> Result<Value> {
        if html || text.trim_start().starts_with('<') {
            session.authenticated = false;
            session.cookies.clear();
            return Err(failure(
                "ARCHERY_SESSION_EXPIRED",
                "Archery 返回 HTML 登录页面；请重新连接，SQL 不会重放",
            ));
        }
        serde_json::from_str(text).map_err(|_| {
            failure(
                "ARCHERY_RESPONSE",
                "Archery JSON 响应格式不受支持；响应内容已隐藏",
            )
        })
    }

    async fn login(&self, user: &str, password: &str) -> Result<()> {
        let mut session = self.session.lock().await;
        let response = self
            .http
            .get(self.endpoint("login/"))
            .send()
            .await
            .map_err(|_| failure("ARCHERY_NETWORK", "Archery 登录连接失败；未自动重试"))?;
        self.receive(response, &mut session).await?;
        if !session.cookies.contains_key("csrftoken") {
            return Err(failure(
                "ARCHERY_CSRF",
                "Archery 登录页未提供默认 csrftoken；自定义认证或 cookie 名暂不支持",
            ));
        }
        session.cookies.remove("sessionid");
        let value = self
            .post_locked(
                "authenticate/",
                &[("username", user), ("password", password)],
                &mut session,
            )
            .await?;
        if value.get("status").and_then(Value::as_i64) != Some(0) {
            return Err(failure(
                "ARCHERY_AUTH",
                "Archery 认证失败；请检查 LDAP 账号、密码或账号锁定状态",
            ));
        }
        if value.get("data") != Some(&Value::Null) || !session.cookies.contains_key("sessionid") {
            return Err(failure(
                "ARCHERY_AUTH_UNSUPPORTED",
                "Archery 未建立完整登录会话；二次认证和单点登录暂不支持",
            ));
        }
        session.authenticated = true;
        Ok(())
    }

    async fn request_locked(
        &self,
        method: reqwest::Method,
        path: &str,
        fields: &[(&str, &str)],
        session: &mut Session,
    ) -> Result<Value> {
        let cookies = session
            .cookies
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("; ");
        let mut url = self.endpoint(path);
        if method == reqwest::Method::GET {
            url.query_pairs_mut().extend_pairs(fields.iter().copied());
        }
        let request = self
            .http
            .request(method.clone(), url)
            .header(header::COOKIE, cookies)
            .header("X-Requested-With", "XMLHttpRequest")
            .header(header::ACCEPT, "application/json");
        let request = if method == reqwest::Method::GET {
            // 官方 v1.11.3 instance_resource 读取 request.GET；CSRF 只放 POST 请求头。
            request
        } else {
            let csrf = session
                .cookies
                .get("csrftoken")
                .ok_or_else(|| failure("ARCHERY_CSRF", "Archery CSRF 会话缺失，请重新连接"))?;
            request
                .header("X-CSRFToken", csrf)
                .header(header::REFERER, self.base.as_str())
                .form(fields)
        };
        let response = request.send().await;
        let response = match response {
            Ok(response) => response,
            Err(_) => {
                session.authenticated = false;
                session.cookies.clear();
                return Err(failure(
                    "ARCHERY_NETWORK",
                    "Archery 请求失败或超时；SQL 不会自动重试，请核对服务端记录并重新连接",
                ));
            }
        };
        let received = self.receive(response, session).await;
        if received.as_ref().err().is_some_and(|e| {
            e.downcast_ref::<crate::error::AppError>()
                .is_some_and(|e| e.code == "ARCHERY_NETWORK")
        }) {
            session.authenticated = false;
            session.cookies.clear();
        }
        let (html, text) = received?;
        self.json_response(html, &text, session)
    }

    async fn post_locked(
        &self,
        path: &str,
        fields: &[(&str, &str)],
        session: &mut Session,
    ) -> Result<Value> {
        self.request_locked(reqwest::Method::POST, path, fields, session)
            .await
    }

    async fn get(&self, path: &str, fields: &[(&str, &str)]) -> Result<Value> {
        let mut session = self.session.lock().await;
        if !session.authenticated {
            return Err(failure(
                "ARCHERY_SESSION_EXPIRED",
                "Archery 会话失效，请重新连接；请求未发送",
            ));
        }
        self.request_locked(reqwest::Method::GET, path, fields, &mut session)
            .await
    }

    async fn post(&self, path: &str, fields: &[(&str, &str)]) -> Result<Value> {
        let mut session = self.session.lock().await;
        if !session.authenticated {
            return Err(failure(
                "ARCHERY_SESSION_EXPIRED",
                "Archery 会话失效，请重新连接；SQL 未发送",
            ));
        }
        self.post_locked(path, fields, &mut session).await
    }

    fn success<'a>(&self, value: &'a Value) -> Result<&'a Value> {
        if value.get("status").and_then(Value::as_i64) != Some(0) {
            return Err(failure(
                "ARCHERY_QUERY_DENIED",
                "Archery 拒绝请求或查询失败；请检查实例、库及查询权限，服务器详情已隐藏",
            ));
        }
        value
            .get("data")
            .ok_or_else(|| failure("ARCHERY_RESPONSE", "Archery 响应缺少 data"))
    }

    async fn resources(&self, database: &str, resource_type: &str) -> Result<Vec<String>> {
        let value = self
            .get(
                "instance/instance_resource/",
                &[
                    ("instance_name", &self.instance),
                    ("resource_type", resource_type),
                    ("db_name", database),
                    ("schema_name", ""),
                    ("tb_name", ""),
                ],
            )
            .await?;
        let data = self.success(&value)?.as_array().ok_or_else(|| {
            failure(
                "ARCHERY_RESPONSE",
                "Archery 目录响应不是名称列表；当前部署协议暂不支持",
            )
        })?;
        // 引擎返回 resource.rows：多数为 [(name,)]，少数引擎直接返回 [name]。
        data.iter()
            .map(|item| {
                let name = match item {
                    Value::String(name) => Some(name.as_str()),
                    Value::Array(row) if row.len() == 1 => row[0].as_str(),
                    _ => None,
                };
                name.filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .ok_or_else(|| {
                        failure("ARCHERY_RESPONSE", "Archery 目录响应必须是名称或单列名称行")
                    })
            })
            .collect()
    }

    async fn instance_type(&self) -> Result<String> {
        if !self.session.lock().await.authenticated {
            return Err(failure(
                "ARCHERY_SESSION_EXPIRED",
                "Archery 会话失效，请重新连接；请求未发送",
            ));
        }
        let mut cached = self.instance_kind.lock().await;
        if let Some(kind) = cached.as_ref() {
            return Ok(kind.clone());
        }
        let kind = match self.get("group/user_all_instances/", &[]).await {
            Ok(value) => pagination::instance_type(&value, &self.instance),
            Err(error)
                if error
                    .downcast_ref::<crate::error::AppError>()
                    .is_some_and(|e| e.code == "ARCHERY_PERMISSION_DENIED") =>
            {
                String::new()
            }
            Err(error) => return Err(error),
        };
        *cached = Some(kind.clone());
        Ok(kind)
    }
}

#[async_trait]
impl HttpAdapter for Archery {
    async fn archery_validate_query_export(&self, sql: &str) -> Result<()> {
        validate_sql(sql)?;
        if self.instance_type().await? != "mssql" {
            return Err(failure(
                "ARCHERY_EXPORT_DIALECT",
                "查询结果分批导出首期仅支持已识别的 SQL Server",
            ));
        }
        let query = pagination::parse(sql)?;
        if query.order_by.is_none() && pagination::top_bound(&query)? != Some(0) {
            return Err(failure(
                "ARCHERY_EXPORT_ORDER",
                "分批导出需要原查询带 ORDER BY，建议包含唯一排序字段；没有发送数据查询",
            ));
        }
        Ok(())
    }
    async fn archery_require_query_download(&self) -> Result<()> {
        let mut session = self.session.lock().await;
        if !session.authenticated {
            return Err(failure(
                "ARCHERY_SESSION_EXPIRED",
                "Archery 会话失效，请重新连接；没有导出",
            ));
        }
        let cookies = session
            .cookies
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect::<Vec<_>>()
            .join("; ");
        let response = self
            .http
            .get(self.endpoint("sqlquery/"))
            .header(header::COOKIE, cookies)
            .header(header::ACCEPT, "text/html")
            .send()
            .await
            .map_err(|_| failure("ARCHERY_NETWORK", "读取 Archery 下载权限失败；没有自动重试"))?;
        let (_, text) = self.receive(response, &mut session).await?;
        query_download_permission(&text)
    }
    async fn plan_query_page(
        &self,
        sql: &str,
        limit: u64,
        offset: u64,
    ) -> Result<Option<crate::http_db::HttpQueryPagePlan>> {
        validate_sql(sql)?;
        // 即使类型已缓存，会话失效仍须报错，不能静默回退或重新登录。
        if !self.session.lock().await.authenticated {
            return Err(failure(
                "ARCHERY_SESSION_EXPIRED",
                "Archery 会话失效，请重新连接；请求未发送",
            ));
        }
        let kind = self.instance_type().await?;
        if kind == "mssql" {
            return pagination::plan_mssql(sql, limit, offset, self.limit).map(Some);
        }
        if !matches!(
            kind.as_str(),
            "mysql" | "pgsql" | "postgresql" | "clickhouse"
        ) {
            return Ok(Some(crate::http_db::HttpQueryPagePlan::unsupported(
                "无法唯一确认实例为 MySQL、PostgreSQL 或 ClickHouse；回退单次有限查询",
            )));
        }
        Ok(Some(pagination::plan(
            sql,
            limit,
            offset,
            self.limit.unwrap_or(limit),
        )?))
    }

    async fn shutdown(&self) {
        let mut session = self.session.lock().await;
        session.authenticated = false;
        session.cookies.clear();
    }

    async fn ping(&self) -> Result<String> {
        // 登录成功不能证明查询权限；用只读目录请求确认会话完整且实例可访问。
        self.resources("", "database").await?;
        Ok("Archery v1.11.3 传统 API / Django Session（未探测服务端版本）".into())
    }

    async fn containers(&self) -> Result<Vec<(String, String)>> {
        Ok(self
            .resources("", "database")
            .await?
            .into_iter()
            .map(|name| (name, String::new()))
            .collect())
    }

    async fn objects(&self, container: &str) -> Result<Vec<String>> {
        if self.instance_type().await? == "mssql" {
            return self.mssql_objects(container).await;
        }
        self.resources(container, "table").await
    }

    async fn table_columns(
        &self,
        database: &str,
        table: &str,
    ) -> Result<Option<Vec<crate::http_db::HttpColumn>>> {
        Ok(Some(
            self.metadata(database, table)
                .await?
                .columns
                .into_iter()
                .map(|column| crate::http_db::HttpColumn {
                    name: column.name,
                    data_type: column.data_type,
                    nullable: column.nullable,
                    primary_key: column.primary_key,
                })
                .collect(),
        ))
    }

    async fn archery_table_metadata(
        &self,
        database: &str,
        table: &str,
    ) -> Result<Option<metadata::Snapshot>> {
        self.metadata(database, table).await.map(Some)
    }

    async fn archery_completion_data(&self, database: &str) -> Result<Option<Value>> {
        if self.instance_type().await? == "mssql" {
            return self.mssql_completion(database).await.map(Some);
        }
        Ok(None)
    }

    async fn rows(
        &self,
        container: &str,
        object: &str,
        offset: u64,
        limit: u64,
    ) -> Result<HttpRows> {
        let database = if container.is_empty() {
            self.default_database.as_str()
        } else {
            container
        };
        let kind = self.browse_kind(database, object).await?;
        let budget = self.limit.map_or(limit, |cap| limit.min(cap));
        let sql = browse_sql(&kind, object, offset, budget)?;
        let limit_num = if self.limit.is_none() {
            "0".to_string()
        } else {
            budget.to_string()
        };
        self.query_rows(database, &sql, &limit_num, Some(budget))
            .await
    }

    async fn count(&self, container: &str, object: &str) -> Result<Option<u64>> {
        let database = if container.is_empty() {
            self.default_database.as_str()
        } else {
            container
        };
        let kind = self.browse_kind(database, object).await?;
        let sql = count_sql(&kind, object)?;
        let r = self.query_rows(database, &sql, "1", Some(1)).await?;
        let value = r
            .rows
            .first()
            .and_then(|row| row.first())
            .and_then(|cell| cell.as_deref())
            .ok_or_else(|| failure("ARCHERY_RESPONSE", "Archery 计数响应为空"))?;
        let total = value
            .trim()
            .parse::<u64>()
            .map_err(|_| failure("ARCHERY_RESPONSE", "Archery 计数响应不是非负整数"))?;
        Ok(Some(total))
    }

    async fn export_page(
        &self,
        _: &str,
        _: &str,
        _: Option<&str>,
        _: u64,
    ) -> Result<HttpExportPage> {
        Err(failure("ARCHERY_EXPORT_UNSUPPORTED", "Archery 不支持表级导出；请在查询页按平台下载权限导出 CSV/JSON，结果受平台查询权限与脱敏规则约束"))
    }

    async fn run(&self, container: &str, _: &str, sql: &str) -> Result<HttpRows> {
        validate_sql(sql)?;
        let database = if container.is_empty() {
            &self.default_database
        } else {
            container
        };
        let mut query = pagination::parse(sql)?;
        let (user_limit, _) = pagination::bounds(&query)?;
        let user_limit = user_limit.or(pagination::top_bound(&query)?);
        let effective_limit = match (user_limit, self.limit) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        // max 始终传 0 让平台按权限计算；SQL 自己的 LIMIT/TOP 另行校验。
        let limit = if self.limit.is_none() {
            0
        } else {
            effective_limit.unwrap_or(0)
        }
        .to_string();
        let cached_kind = self.instance_kind.lock().await.clone();
        let kind = if self.limit.is_none() {
            self.instance_type().await?
        } else {
            cached_kind.unwrap_or_default()
        };
        if kind == "mssql" {
            if matches!(
                &query.limit_clause,
                Some(sqlparser::ast::LimitClause::OffsetCommaLimit { .. })
                    | Some(sqlparser::ast::LimitClause::LimitOffset { limit: Some(_), .. })
            ) {
                return Err(sql_denied(
                    "SQL Server 请使用 TOP 或 OFFSET/FETCH，不能使用 LIMIT",
                ));
            }
            let paged = query.fetch.is_some();
            if paged {
                let page =
                    pagination::plan_mssql(sql, effective_limit.unwrap_or(200), 0, self.limit)?;
                return self
                    .query_rows(
                        database,
                        page.sql.as_deref().expect("有效FETCH页"),
                        &limit,
                        effective_limit,
                    )
                    .await;
            }
            if let sqlparser::ast::SetExpr::Select(select) = query.body.as_mut() {
                if select.top.is_none() {
                    select.top = Some(sqlparser::ast::Top {
                        with_ties: false,
                        percent: false,
                        quantity: Some(sqlparser::ast::TopQuantity::Constant(
                            effective_limit.unwrap_or(i32::MAX as u64),
                        )),
                    });
                }
            }
            return self
                .query_rows(database, &query.to_string(), &limit, effective_limit)
                .await;
        }
        self.query_rows(database, sql, &limit, effective_limit)
            .await
    }
}

impl Archery {
    /// 表数据浏览所需方言：优先实例目录类型；拿不到时用 SQL Server 目录证明 mssql。
    async fn browse_kind(&self, database: &str, table: &str) -> Result<String> {
        let kind = self.instance_type().await?;
        if !kind.is_empty() {
            return Ok(kind);
        }
        if self.metadata(database, table).await.is_ok() {
            *self.instance_kind.lock().await = Some("mssql".into());
            return Ok("mssql".into());
        }
        Err(failure(
            "ARCHERY_BROWSE_DIALECT",
            "无法确认 Archery 实例类型（需要平台实例目录权限或 SQL Server 目录）；未发送表数据查询",
        ))
    }

    async fn query_rows(
        &self,
        database: &str,
        sql: &str,
        limit: &str,
        response_limit: Option<u64>,
    ) -> Result<HttpRows> {
        let value = self
            .post(
                "query/",
                &[
                    ("instance_name", &self.instance),
                    ("db_name", database),
                    ("schema_name", ""),
                    ("tb_name", ""),
                    ("sql_content", sql),
                    ("limit_num", limit),
                ],
            )
            .await?;
        let data = self.success(&value)?;
        if data
            .get("error")
            .is_some_and(|error| !error.is_null() && error.as_str() != Some(""))
        {
            return Err(failure(
                "ARCHERY_QUERY_FAILED",
                "Archery 查询失败；服务端错误详情已隐藏，请在 Archery 中核对",
            ));
        }
        let columns = data
            .get("column_list")
            .and_then(Value::as_array)
            .ok_or_else(|| failure("ARCHERY_RESPONSE", "Archery 查询响应缺少 column_list"))?
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| failure("ARCHERY_RESPONSE", "Archery 列名格式无效"))
            })
            .collect::<Result<Vec<_>>>()?;
        let raw_rows = data
            .get("rows")
            .and_then(Value::as_array)
            .ok_or_else(|| failure("ARCHERY_RESPONSE", "Archery 查询响应缺少 rows"))?;
        if response_limit.is_some_and(|limit| raw_rows.len() as u64 > limit) {
            return Err(failure(
                "ARCHERY_RESPONSE_LIMIT",
                "Archery 返回行数超过请求上限，已拒绝响应；不会重查",
            ));
        }
        let rows = raw_rows
            .iter()
            .map(|row| {
                let row = row
                    .as_array()
                    .filter(|row| row.len() == columns.len())
                    .ok_or_else(|| failure("ARCHERY_RESPONSE", "Archery 查询列数与行宽不一致"))?;
                row.iter()
                    .map(|cell| match cell {
                        Value::Null => Ok(None),
                        Value::String(text) => Ok(Some(text.clone())),
                        Value::Number(_) | Value::Bool(_) => Ok(Some(cell.to_string())),
                        _ => Err(failure(
                            "ARCHERY_RESPONSE",
                            "Archery 结果包含不受支持的嵌套值",
                        )),
                    })
                    .collect::<Result<Vec<_>>>()
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(HttpRows { columns, rows })
    }
}

/// 官方v1.11.3查询页由服务端权限生成showExport；只识别固定形状，不执行HTML/JavaScript。
fn query_download_permission(page: &str) -> Result<()> {
    if !page.contains("id=\"form-sqlquery\"") || !page.contains("id=\"sql_content_editor\"") {
        return Err(failure(
            "ARCHERY_DOWNLOAD_UNKNOWN",
            "无法确认 Archery 查询页及下载权限；未导出，请核对平台版本或重新登录",
        ));
    }
    let mut allowed = None;
    for line in page
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("var showExport"))
    {
        let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
        let value = match compact.trim_end_matches(';') {
            "varshowExport=1===1" => true,
            "varshowExport=0===1" => false,
            _ => {
                return Err(failure(
                    "ARCHERY_DOWNLOAD_UNKNOWN",
                    "Archery 下载权限格式无法确认；没有导出",
                ))
            }
        };
        if allowed.is_some_and(|previous| previous != value) {
            return Err(failure(
                "ARCHERY_DOWNLOAD_UNKNOWN",
                "Archery 下载权限回执不一致；没有导出",
            ));
        }
        allowed = Some(value);
    }
    match allowed {
        Some(true) => Ok(()),
        Some(false) => Err(failure(
            "ARCHERY_DOWNLOAD_DENIED",
            "当前 Archery 账号没有查询结果下载权限（sql.query_download）；没有导出",
        )),
        None => Err(failure(
            "ARCHERY_DOWNLOAD_UNKNOWN",
            "平台没有返回可验证的查询结果下载权限；没有导出",
        )),
    }
}

/// 表数据浏览的标识符引用：仅平台目录返回的表名，按实例方言引用。
fn browse_identifier(kind: &str, name: &str) -> Result<String> {
    if name.is_empty() || name.chars().any(char::is_control) {
        return Err(failure(
            "ARCHERY_BROWSE_IDENT",
            "表名无效；未发送表数据查询",
        ));
    }
    Ok(match kind {
        "mssql" => format!("[{}]", name.replace(']', "]]")),
        "mysql" | "mariadb" => format!("`{}`", name.replace('`', "``")),
        _ => format!("\"{}\"", name.replace('"', "\"\"")),
    })
}

fn browse_sql(kind: &str, table: &str, offset: u64, limit: u64) -> Result<String> {
    let table = browse_identifier(kind, table)?;
    Ok(match kind {
        "mssql" if limit == 0 => format!("SELECT TOP 0 * FROM {table}"),
        "mssql" => format!(
            "SELECT * FROM {table} ORDER BY (SELECT NULL) OFFSET {offset} ROWS FETCH NEXT {limit} ROWS ONLY"
        ),
        _ => format!("SELECT * FROM {table} LIMIT {limit} OFFSET {offset}"),
    })
}

fn count_sql(kind: &str, table: &str) -> Result<String> {
    let table = browse_identifier(kind, table)?;
    Ok(match kind {
        "mssql" => format!("SELECT COUNT_BIG(*) AS c FROM {table}"),
        _ => format!("SELECT COUNT(*) AS c FROM {table}"),
    })
}

#[cfg(test)]
#[path = "archery_tests.rs"]
mod tests;

#[path = "archery_pagination.rs"]
mod pagination;

#[path = "archery_metadata.rs"]
pub(crate) mod metadata;

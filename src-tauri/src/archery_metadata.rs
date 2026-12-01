//! SQL Server 元数据只读模板。仅走 query/，不用描述接口绕过权限。
use super::{failure, Archery};
use crate::{http_db::HttpRows, models::ColumnInfo};
use anyhow::Result;
use serde::Serialize;
use sqlparser::{dialect::MsSqlDialect, parser::Parser, tokenizer::Token};

#[derive(Debug, Serialize)]
pub(crate) struct Section {
    pub title: String,
    pub sql: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Option<String>>>,
}

#[derive(Debug, Serialize)]
pub(crate) struct Snapshot {
    pub database: String,
    pub schema: String,
    pub table: String,
    pub sections: Vec<Section>,
    pub ddl: String,
    pub warnings: Vec<String>,
    pub columns: Vec<ColumnInfo>,
}

impl Snapshot {
    pub(crate) fn table_schema(&self) -> Result<crate::models::TableSchema> {
        let mut indexes = std::collections::BTreeMap::<i64, crate::models::IndexInfo>::new();
        let data = &self.sections[1];
        let raw = HttpRows {
            columns: data.columns.clone(),
            rows: data.rows.clone(),
        };
        let mut rows = raw.rows.iter().collect::<Vec<_>>();
        rows.sort_by_key(|row| {
            (
                number(&raw, row, "index_id").unwrap_or(0),
                number(&raw, row, "key_ordinal").unwrap_or(0),
            )
        });
        for row in rows {
            let id = number(&raw, row, "index_id")?;
            let index = indexes.entry(id).or_insert(crate::models::IndexInfo {
                name: required(&raw, row, "index_name")?.into(),
                columns: Vec::new(),
                unique: bit(&raw, row, "is_unique")?,
                primary: bit(&raw, row, "is_primary_key")?,
                method: Some(required(&raw, row, "index_type")?.into()),
            });
            if !bit(&raw, row, "is_included_column")? {
                index
                    .columns
                    .push(required(&raw, row, "column_name")?.into());
            }
        }
        let mut foreign_keys =
            std::collections::BTreeMap::<String, crate::models::ForeignKeyInfo>::new();
        let data = &self.sections[3];
        let raw = HttpRows {
            columns: data.columns.clone(),
            rows: data.rows.clone(),
        };
        for row in &raw.rows {
            let name = required(&raw, row, "constraint_name")?.to_owned();
            let fk = foreign_keys
                .entry(name.clone())
                .or_insert(crate::models::ForeignKeyInfo {
                    name,
                    columns: Vec::new(),
                    ref_schema: Some(required(&raw, row, "ref_schema")?.into()),
                    ref_table: required(&raw, row, "ref_table")?.into(),
                    ref_columns: Vec::new(),
                    on_update: Some(required(&raw, row, "on_update")?.replace('_', " ")),
                    on_delete: Some(required(&raw, row, "on_delete")?.replace('_', " ")),
                });
            fk.columns.push(required(&raw, row, "column_name")?.into());
            fk.ref_columns
                .push(required(&raw, row, "ref_column")?.into());
        }
        Ok(crate::models::TableSchema {
            table: format!("{}.{}", quote(&self.schema), quote(&self.table)),
            database: self.database.clone(),
            columns: self.columns.clone(),
            indexes: indexes.into_values().collect(),
            foreign_keys: foreign_keys.into_values().collect(),
            comment: None,
            engine: None,
            collation: None,
            row_count: None,
        })
    }
}

fn invalid(message: &str) -> anyhow::Error {
    failure("ARCHERY_METADATA_INVALID", message)
}
fn quote(name: &str) -> String {
    format!("[{}]", name.replace(']', "]]"))
}
fn literal(name: &str) -> String {
    format!("N'{}'", name.replace('\'', "''"))
}

fn target(name: &str) -> Result<(Option<String>, String)> {
    if name.len() > 1024 || name.chars().any(char::is_control) {
        return Err(invalid("表名无效"));
    }
    let tokens = sqlparser::tokenizer::Tokenizer::new(&MsSqlDialect {}, name)
        .tokenize()
        .map_err(|_| invalid("表名无法解析"))?;
    if tokens.iter().any(|token| {
        matches!(
            token,
            Token::Whitespace(
                sqlparser::tokenizer::Whitespace::SingleLineComment { .. }
                    | sqlparser::tokenizer::Whitespace::MultiLineComment(_)
            )
        )
    }) {
        return Err(invalid("表名不接受 SQL 注释"));
    }
    let mut parser = Parser::new(&MsSqlDialect {})
        .try_with_sql(name)
        .map_err(|_| invalid("表名无法解析"))?;
    let name = parser
        .parse_object_name(false)
        .map_err(|_| invalid("表名无法解析"))?;
    if parser.peek_token().token != Token::EOF || !(1..=2).contains(&name.0.len()) {
        return Err(invalid(
            "仅接受表名或 schema.table，不接受跨库名称及 SQL 片段",
        ));
    }
    let parts = name
        .0
        .iter()
        .map(|p| {
            p.as_ident()
                .map(|i| i.value.clone())
                .filter(|s| !s.is_empty())
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| invalid("表名无效"))?;
    Ok(if parts.len() == 2 {
        (Some(parts[0].clone()), parts[1].clone())
    } else {
        (None, parts[0].clone())
    })
}

fn cell<'a>(data: &'a HttpRows, row: &'a [Option<String>], name: &str) -> Result<Option<&'a str>> {
    let index = data
        .columns
        .iter()
        .position(|c| c.eq_ignore_ascii_case(name))
        .ok_or_else(|| invalid("元数据缺少必需列"))?;
    Ok(row
        .get(index)
        .ok_or_else(|| invalid("元数据行宽无效"))?
        .as_deref())
}
fn required<'a>(data: &'a HttpRows, row: &'a [Option<String>], name: &str) -> Result<&'a str> {
    cell(data, row, name)?
        .filter(|v| !v.is_empty())
        .ok_or_else(|| invalid("元数据必需属性为空"))
}
fn bit(data: &HttpRows, row: &[Option<String>], name: &str) -> Result<bool> {
    match required(data, row, name)? {
        "1" | "true" => Ok(true),
        "0" | "false" => Ok(false),
        _ => Err(invalid("元数据布尔属性无效")),
    }
}
fn number(data: &HttpRows, row: &[Option<String>], name: &str) -> Result<i64> {
    required(data, row, name)?
        .parse()
        .map_err(|_| invalid("元数据整数属性无效"))
}

/// 总行数来自同条 SELECT 的窗口，能检测平台 fetchmany 导致的静默截断。
fn complete(mut data: HttpRows) -> Result<HttpRows> {
    let total = data
        .columns
        .iter()
        .position(|c| c.eq_ignore_ascii_case("__total"))
        .ok_or_else(|| invalid("元数据缺少完整性证据"))?;
    for row in &data.rows {
        if row.len() != data.columns.len()
            || row[total].as_deref().and_then(|v| v.parse::<usize>().ok()) != Some(data.rows.len())
        {
            return Err(failure(
                "ARCHERY_METADATA_TRUNCATED",
                "元数据结果被平台行数限制截断或总数不一致；请调整授权后重试，未使用业务数据采样",
            ));
        }
    }
    data.columns.remove(total);
    for row in &mut data.rows {
        row.remove(total);
    }
    Ok(data)
}

const TABLES: &str = "SELECT TOP (2147483647) s.name AS schema_name, t.name AS table_name, t.object_id, COUNT(*) OVER () AS __total FROM sys.tables t INNER JOIN sys.schemas s ON s.schema_id = t.schema_id WHERE t.is_ms_shipped = 0";
// 补全只需要关系身份、字段、类型与备注，不能依赖索引/约束/DDL读取成功。
const COMPLETION: &str = "SELECT TOP (2147483647) s.name AS schema_name, t.name AS table_name, CONVERT(nvarchar(max), tp.value) AS table_comment, c.column_id, c.name AS column_name, ts.name AS type_schema, ty.name AS data_type, ty.is_user_defined, c.max_length, c.precision AS numeric_precision, c.scale AS numeric_scale, CONVERT(nvarchar(max), cp.value) AS comment, COUNT(*) OVER () AS __total FROM sys.tables t INNER JOIN sys.schemas s ON s.schema_id = t.schema_id LEFT JOIN sys.columns c ON c.object_id = t.object_id LEFT JOIN sys.types ty ON ty.user_type_id = c.user_type_id LEFT JOIN sys.schemas ts ON ts.schema_id = ty.schema_id LEFT JOIN sys.extended_properties tp ON tp.class = 1 AND tp.major_id = t.object_id AND tp.minor_id = 0 AND tp.name = N'MS_Description' LEFT JOIN sys.extended_properties cp ON cp.class = 1 AND cp.major_id = t.object_id AND cp.minor_id = c.column_id AND cp.name = N'MS_Description' WHERE t.is_ms_shipped = 0 ORDER BY s.name, t.name, c.column_id";
const COLUMNS: &str = "SELECT TOP (2147483647) c.column_id, c.name AS column_name, ts.name AS type_schema, ty.name AS data_type, ty.is_user_defined, c.max_length, c.precision AS numeric_precision, c.scale AS numeric_scale, c.is_nullable, c.is_identity, CONVERT(nvarchar(max), ic.seed_value) AS identity_seed, CONVERT(nvarchar(max), ic.increment_value) AS identity_increment, c.collation_name, dc.name AS default_name, dc.definition AS default_value, cc.definition AS computed_definition, cc.is_persisted, CONVERT(nvarchar(max), ep.value) AS comment, COUNT(*) OVER () AS __total FROM sys.columns c INNER JOIN sys.types ty ON ty.user_type_id = c.user_type_id INNER JOIN sys.schemas ts ON ts.schema_id = ty.schema_id LEFT JOIN sys.identity_columns ic ON ic.object_id = c.object_id AND ic.column_id = c.column_id LEFT JOIN sys.default_constraints dc ON dc.object_id = c.default_object_id LEFT JOIN sys.computed_columns cc ON cc.object_id = c.object_id AND cc.column_id = c.column_id LEFT JOIN sys.extended_properties ep ON ep.class = 1 AND ep.major_id = c.object_id AND ep.minor_id = c.column_id AND ep.name = N'MS_Description'";
const INDEXES: &str = "SELECT TOP (2147483647) i.index_id, i.name AS index_name, i.type_desc AS index_type, i.is_unique, i.is_primary_key, i.is_unique_constraint, i.is_disabled, i.filter_definition, ic.index_column_id, ic.key_ordinal, ic.is_descending_key, ic.is_included_column, c.name AS column_name, COUNT(*) OVER () AS __total FROM sys.indexes i INNER JOIN sys.index_columns ic ON ic.object_id = i.object_id AND ic.index_id = i.index_id INNER JOIN sys.columns c ON c.object_id = ic.object_id AND c.column_id = ic.column_id";
const CHECKS: &str = "SELECT TOP (2147483647) name AS constraint_name, definition, is_disabled, is_not_trusted, COUNT(*) OVER () AS __total FROM sys.check_constraints";
const FOREIGN_KEYS: &str = "SELECT TOP (2147483647) fk.name AS constraint_name, fkc.constraint_column_id, c.name AS column_name, rs.name AS ref_schema, rt.name AS ref_table, rc.name AS ref_column, fk.delete_referential_action_desc AS on_delete, fk.update_referential_action_desc AS on_update, fk.is_disabled, fk.is_not_trusted, COUNT(*) OVER () AS __total FROM sys.foreign_keys fk INNER JOIN sys.foreign_key_columns fkc ON fkc.constraint_object_id = fk.object_id INNER JOIN sys.columns c ON c.object_id = fkc.parent_object_id AND c.column_id = fkc.parent_column_id INNER JOIN sys.tables rt ON rt.object_id = fkc.referenced_object_id INNER JOIN sys.schemas rs ON rs.schema_id = rt.schema_id INNER JOIN sys.columns rc ON rc.object_id = fkc.referenced_object_id AND rc.column_id = fkc.referenced_column_id";

impl Archery {
    pub(super) async fn mssql_completion(&self, database: &str) -> Result<serde_json::Value> {
        use serde_json::{json, Map, Value};
        if database.is_empty() || database.chars().any(char::is_control) {
            return Err(invalid("请选择数据库"));
        }
        let data = self.metadata_query(database, COMPLETION).await?;
        let mut out = Map::new();
        let mut relations = Map::new();
        let mut columns = Map::new();
        let mut schemas = std::collections::BTreeSet::new();
        for row in &data.rows {
            let schema = required(&data, row, "schema_name")?;
            let table = required(&data, row, "table_name")?;
            let key = format!("{}.{}", quote(schema), quote(table));
            schemas.insert(schema.to_owned());
            relations.entry(key.clone()).or_insert(json!({
                "kind": "table", "comment": cell(&data, row, "table_comment")?,
                "columns_known": false, "name_parts": [schema, table],
            }));
            let names = out
                .entry(key.clone())
                .or_insert(json!([]))
                .as_array_mut()
                .unwrap();
            let fields = columns
                .entry(key.clone())
                .or_insert(json!({}))
                .as_object_mut()
                .unwrap();
            // 保留没有可见字段的表，但不把未知字段伪装成已知空表。
            if cell(&data, row, "column_name")?.is_some() {
                let name = required(&data, row, "column_name")?;
                if fields.contains_key(name) {
                    return Err(invalid("补全目录有重复字段"));
                }
                fields.insert(
                    name.into(),
                    json!({
                        "type": data_type(&data, row)?, "comment": cell(&data, row, "comment")?,
                    }),
                );
                names.push(json!(name));
                relations.get_mut(&key).unwrap()["columns_known"] = json!(true);
            }
        }
        out.insert(
            "__tables__".into(),
            json!(relations.keys().collect::<Vec<_>>()),
        );
        out.insert("__views__".into(), json!([]));
        out.insert("__schemas__".into(), json!(schemas));
        out.insert(
            "__meta__".into(),
            json!({
                "version": 3, "schema": database, "dialect": "mssql",
                "relations": relations, "columns": columns,
            }),
        );
        Ok(Value::Object(out))
    }

    async fn metadata_query(&self, database: &str, sql: &str) -> Result<HttpRows> {
        // 模板固定且只读；Unicode 名称作为转义字面值，object_id 只取自验证后的正整数。
        // 显式 TOP 防止已核对服务端把整个 SQL（含大小写敏感字面量）转换为小写。
        complete(self.query_rows(database, sql, "0", None).await?)
    }
    async fn require_mssql(&self) -> Result<()> {
        if self.instance_type().await? != "mssql" {
            return Err(failure(
                "ARCHERY_SCHEMA_UNSUPPORTED",
                "只读结构首期支持已确认的 SQL Server 实例；无法识别或其他类型暂不支持",
            ));
        }
        Ok(())
    }
    pub(super) async fn mssql_objects(&self, database: &str) -> Result<Vec<String>> {
        let data = self
            .metadata_query(database, &format!("{TABLES} ORDER BY s.name, t.name"))
            .await?;
        data.rows
            .iter()
            .map(|r| {
                Ok(format!(
                    "{}.{}",
                    quote(required(&data, r, "schema_name")?),
                    quote(required(&data, r, "table_name")?)
                ))
            })
            .collect()
    }
    pub(super) async fn metadata(&self, database: &str, name: &str) -> Result<Snapshot> {
        let (schema, table) = target(name)?;
        if database.is_empty() || database.chars().any(char::is_control) {
            return Err(invalid("请选择数据库"));
        }
        self.require_mssql().await?;
        let mut resolve = format!("{TABLES} AND t.name = {}", literal(&table));
        if let Some(schema) = schema {
            resolve.push_str(&format!(" AND s.name = {}", literal(&schema)));
        }
        let resolved = self.metadata_query(database, &resolve).await?;
        if resolved.rows.len() != 1 {
            return Err(failure("ARCHERY_METADATA_TARGET", "未找到唯一可见表；可能没有权限、表不存在或多个 schema 中有同名表，请刷新后选择带 schema 的表名"));
        }
        let row = &resolved.rows[0];
        let schema = required(&resolved, row, "schema_name")?.to_owned();
        let table = required(&resolved, row, "table_name")?.to_owned();
        let (requested_schema, requested_table) = target(name)?;
        if requested_table != table || requested_schema.as_ref().is_some_and(|s| s != &schema) {
            return Err(invalid(
                "元数据返回的 schema/表名与目标不符，请刷新后重新选择",
            ));
        }
        let object_id = number(&resolved, row, "object_id")?;
        if object_id <= 0 {
            return Err(invalid("表对象身份无效"));
        }
        let templates = [
            ("字段", format!("{COLUMNS} WHERE c.object_id = {object_id} ORDER BY c.column_id")),
            ("索引", format!("{INDEXES} WHERE i.object_id = {object_id} AND i.index_id > 0 ORDER BY i.index_id, ic.index_column_id")),
            ("检查约束", format!("{CHECKS} WHERE parent_object_id = {object_id} ORDER BY name")),
            ("外键", format!("{FOREIGN_KEYS} WHERE fk.parent_object_id = {object_id} ORDER BY fk.name, fkc.constraint_column_id")),
        ];
        let mut sections = Vec::new();
        let mut results = Vec::new();
        for (title, sql) in templates {
            let data = self.metadata_query(database, &sql).await?;
            sections.push(Section {
                title: title.into(),
                sql,
                columns: data.columns.clone(),
                rows: data.rows.clone(),
            });
            results.push(data);
        }
        if results[0].rows.is_empty() {
            return Err(invalid("字段元数据为空，不能确认表结构"));
        }
        // 目录请求间无法持有数据库事务；末次核对对象身份，防止读取期间同名表被重建。
        let after = self.metadata_query(database, &resolve).await?;
        if after.rows.len() != 1 || number(&after, &after.rows[0], "object_id")? != object_id {
            return Err(invalid("读取期间表身份已变化，请重试"));
        }
        let (columns, ddl) = build(&schema, &table, &results)?;
        Ok(Snapshot { database: database.into(), schema, table, sections, ddl, columns,
            warnings: vec!["仅展示当前平台账号可见的目录；多次请求不构成一致性快照。建表 SQL 为结构参考，不含分区、压缩、权限、触发器及完整存储选项，不用于完整备份还原。".into()] })
    }
}

fn data_type(data: &HttpRows, row: &[Option<String>]) -> Result<String> {
    let name = required(data, row, "data_type")?;
    if bit(data, row, "is_user_defined")? {
        return Ok(format!(
            "{}.{}",
            quote(required(data, row, "type_schema")?),
            quote(name)
        ));
    }
    let length = number(data, row, "max_length")?;
    let precision = number(data, row, "numeric_precision")?;
    let scale = number(data, row, "numeric_scale")?;
    let suffix = match name.to_ascii_lowercase().as_str() {
        "nvarchar" | "nchar" => format!(
            "({})",
            if length == -1 {
                "max".into()
            } else {
                (length / 2).to_string()
            }
        ),
        "varchar" | "char" | "varbinary" | "binary" => format!(
            "({})",
            if length == -1 {
                "max".into()
            } else {
                length.to_string()
            }
        ),
        "decimal" | "numeric" => format!("({precision},{scale})"),
        "datetime2" | "datetimeoffset" | "time" => format!("({scale})"),
        "float" => format!("({precision})"),
        _ => String::new(),
    };
    Ok(format!("{}{suffix}", quote(name)))
}

fn build(schema: &str, table: &str, results: &[HttpRows]) -> Result<(Vec<ColumnInfo>, String)> {
    let (data, indexes, checks, fks) = (&results[0], &results[1], &results[2], &results[3]);
    let full = format!("{}.{}", quote(schema), quote(table));
    let mut definitions = Vec::new();
    let mut columns = Vec::new();
    let mut names = std::collections::HashSet::new();
    for row in &data.rows {
        let name = required(data, row, "column_name")?.to_owned();
        if !names.insert(name.clone()) {
            return Err(invalid("字段目录有重复名称"));
        }
        let ty = data_type(data, row)?;
        let nullable = bit(data, row, "is_nullable")?;
        let identity = bit(data, row, "is_identity")?;
        let default = cell(data, row, "default_value")?.map(str::to_owned);
        let primary = indexes
            .rows
            .iter()
            .try_fold(false, |found, r| -> Result<bool> {
                Ok(found
                    || (bit(indexes, r, "is_primary_key")?
                        && required(indexes, r, "column_name")? == name))
            })?;
        let mut definition = if let Some(computed) = cell(data, row, "computed_definition")? {
            format!(
                "{} AS {}{}",
                quote(&name),
                computed,
                if bit(data, row, "is_persisted")? {
                    " PERSISTED"
                } else {
                    ""
                }
            )
        } else {
            let mut definition = format!("{} {ty}", quote(&name));
            if let Some(collation) = cell(data, row, "collation_name")? {
                definition.push_str(&format!(" COLLATE {}", quote(collation)));
            }
            if identity {
                let seed = required(data, row, "identity_seed")?;
                let increment = required(data, row, "identity_increment")?;
                if ![seed, increment]
                    .iter()
                    .all(|s| s.bytes().all(|b| b.is_ascii_digit() || b"-+.".contains(&b)))
                {
                    return Err(invalid("IDENTITY 属性无效"));
                }
                definition.push_str(&format!(" IDENTITY({seed},{increment})"));
            }
            definition.push_str(if nullable { " NULL" } else { " NOT NULL" });
            if let Some(value) = &default {
                definition.push_str(&format!(
                    " CONSTRAINT {} DEFAULT {value}",
                    quote(required(data, row, "default_name")?)
                ));
            }
            definition
        };
        definition.insert_str(0, "  ");
        definitions.push(definition);
        columns.push(ColumnInfo {
            name,
            data_type: ty,
            nullable,
            default,
            primary_key: primary,
            auto_increment: identity,
            comment: cell(data, row, "comment")?.map(str::to_owned),
            length: {
                let length = number(data, row, "max_length")?;
                let unicode = matches!(required(data, row, "data_type")?, "nvarchar" | "nchar");
                if matches!(
                    required(data, row, "data_type")?,
                    "nvarchar" | "nchar" | "varchar" | "char" | "binary" | "varbinary"
                ) && length >= 0
                {
                    u32::try_from(if unicode { length / 2 } else { length }).ok()
                } else {
                    None
                }
            },
            precision: u32::try_from(number(data, row, "numeric_precision")?)
                .ok()
                .filter(|n| *n > 0),
            scale: u32::try_from(number(data, row, "numeric_scale")?).ok(),
        });
    }
    let mut index_sql = Vec::new();
    let mut groups = std::collections::BTreeMap::<i64, Vec<&Vec<Option<String>>>>::new();
    for row in &indexes.rows {
        groups
            .entry(number(indexes, row, "index_id")?)
            .or_default()
            .push(row);
    }
    for rows in groups.values() {
        let row = rows[0];
        let name = required(indexes, row, "index_name")?;
        let kind = required(indexes, row, "index_type")?;
        let mut keys = rows
            .iter()
            .filter(|r| number(indexes, r, "key_ordinal").unwrap_or(0) > 0)
            .copied()
            .collect::<Vec<_>>();
        keys.sort_by_key(|r| number(indexes, r, "key_ordinal").unwrap_or(0));
        let key_sql = keys
            .iter()
            .map(|r| {
                Ok(format!(
                    "{} {}",
                    quote(required(indexes, r, "column_name")?),
                    if bit(indexes, r, "is_descending_key")? {
                        "DESC"
                    } else {
                        "ASC"
                    }
                ))
            })
            .collect::<Result<Vec<_>>>()?
            .join(", ");
        if !matches!(kind, "CLUSTERED" | "NONCLUSTERED") || key_sql.is_empty() {
            index_sql.push(format!(
                "-- 索引 {} 类型 {} 未生成参考 DDL，请查看索引原始目录。",
                quote(name),
                quote(kind)
            ));
            continue;
        }
        if bit(indexes, row, "is_primary_key")? || bit(indexes, row, "is_unique_constraint")? {
            definitions.push(format!(
                "  CONSTRAINT {} {} {kind} ({key_sql})",
                quote(name),
                if bit(indexes, row, "is_primary_key")? {
                    "PRIMARY KEY"
                } else {
                    "UNIQUE"
                }
            ));
        } else {
            let included = rows
                .iter()
                .filter_map(|r| {
                    if bit(indexes, r, "is_included_column").ok()? {
                        cell(indexes, r, "column_name").ok().flatten().map(quote)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            let mut statement = format!(
                "CREATE {}{kind} INDEX {} ON {full} ({key_sql})",
                if bit(indexes, row, "is_unique")? {
                    "UNIQUE "
                } else {
                    ""
                },
                quote(name)
            );
            if !included.is_empty() {
                statement.push_str(&format!(" INCLUDE ({})", included.join(", ")));
            }
            if let Some(filter) = cell(indexes, row, "filter_definition")? {
                statement.push_str(&format!(" WHERE {filter}"));
            }
            index_sql.push(format!("{statement};"));
        }
        if bit(indexes, row, "is_disabled")? {
            index_sql.push(format!("ALTER INDEX {} ON {full} DISABLE;", quote(name)));
        }
    }
    for row in &checks.rows {
        let name = quote(required(checks, row, "constraint_name")?);
        definitions.push(format!(
            "  CONSTRAINT {name} CHECK {}",
            required(checks, row, "definition")?
        ));
        if bit(checks, row, "is_disabled")? || bit(checks, row, "is_not_trusted")? {
            index_sql.push(format!(
                "-- 检查约束 {name} 的禁用/信任状态见目录，参考定义未恢复该状态。"
            ));
        }
    }
    let mut groups = std::collections::BTreeMap::<String, Vec<&Vec<Option<String>>>>::new();
    for row in &fks.rows {
        groups
            .entry(required(fks, row, "constraint_name")?.into())
            .or_default()
            .push(row);
    }
    for (name, mut rows) in groups {
        rows.sort_by_key(|r| number(fks, r, "constraint_column_id").unwrap_or(0));
        let first = rows[0];
        let cols = rows
            .iter()
            .map(|r| required(fks, r, "column_name").map(quote))
            .collect::<Result<Vec<_>>>()?
            .join(", ");
        let refs = rows
            .iter()
            .map(|r| required(fks, r, "ref_column").map(quote))
            .collect::<Result<Vec<_>>>()?
            .join(", ");
        let mut definition = format!(
            "  CONSTRAINT {} FOREIGN KEY ({cols}) REFERENCES {}.{} ({refs})",
            quote(&name),
            quote(required(fks, first, "ref_schema")?),
            quote(required(fks, first, "ref_table")?)
        );
        for (prop, clause) in [("on_delete", "DELETE"), ("on_update", "UPDATE")] {
            let action = required(fks, first, prop)?;
            if !matches!(action, "NO_ACTION" | "CASCADE" | "SET_NULL" | "SET_DEFAULT") {
                return Err(invalid("外键动作未知"));
            }
            definition.push_str(&format!(" ON {clause} {}", action.replace('_', " ")));
        }
        definitions.push(definition);
        if bit(fks, first, "is_disabled")? || bit(fks, first, "is_not_trusted")? {
            index_sql.push(format!(
                "-- 外键 {} 的禁用/信任状态见目录，参考定义未恢复该状态。",
                quote(&name)
            ));
        }
    }
    Ok((columns,format!("-- SQL Server 建表参考 SQL；仅供阅读，不代表完整定义或备份。\nCREATE TABLE {full} (\n{}\n);\n{}",definitions.join(",\n"),index_sql.join("\n"))))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn target_is_schema_aware_and_not_sql() {
        assert_eq!(
            target("[sales].[Order.Items]").unwrap(),
            (Some("sales".into()), "Order.Items".into())
        );
        assert_eq!(
            target("[a]]b].[t'中文]").unwrap(),
            (Some("a]b".into()), "t'中文".into())
        );
        for name in [
            "a.b.c",
            "t; DELETE FROM t",
            "t JOIN x ON 1=1",
            "t --comment",
            "",
        ] {
            assert!(target(name).is_err(), "{name}");
        }
        assert_eq!(literal("A'中文"), "N'A''中文'");
    }
    #[test]
    fn truncation_is_not_a_complete_schema() {
        assert!(complete(HttpRows {
            columns: vec!["name".into(), "__total".into()],
            rows: vec![vec![Some("id".into()), Some("2".into())]]
        })
        .is_err());
    }
}

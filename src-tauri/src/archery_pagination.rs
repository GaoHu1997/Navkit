//! 有限 SELECT 的原始范围与客户端分页合成；不使用派生表。
use super::{sql_denied, validate_sql};
use crate::http_db::HttpQueryPagePlan;
use anyhow::Result;
use serde_json::Value;
use sqlparser::{ast::*, dialect::GenericDialect, parser::Parser};

pub(super) fn parse(sql: &str) -> Result<Box<Query>> {
    let mut statements = Parser::parse_sql(&GenericDialect {}, sql)
        .or_else(|_| Parser::parse_sql(&sqlparser::dialect::MsSqlDialect {}, sql))
        .map_err(|_| sql_denied("SQL 解析失败"))?;
    if statements.len() != 1 {
        return Err(sql_denied("仅允许单条 SELECT"));
    }
    match statements.remove(0) {
        Statement::Query(query) => Ok(query),
        _ => Err(sql_denied("仅允许单条 SELECT")),
    }
}

fn integer(expr: &Expr) -> Result<u64> {
    if let Expr::Value(value) = expr {
        if let sqlparser::ast::Value::Number(n, false) = &value.value {
            if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) {
                if let Ok(n) = n.parse() {
                    return Ok(n);
                }
            }
        }
    }
    Err(sql_denied("LIMIT/OFFSET 仅接受 u64 范围内的非负整数字面值"))
}

pub(super) fn bounds(query: &Query) -> Result<(Option<u64>, u64)> {
    let (limit, offset) = match &query.limit_clause {
        None => Ok((None, 0)),
        Some(LimitClause::LimitOffset {
            limit,
            offset,
            limit_by,
        }) if limit_by.is_empty() => {
            let limit = limit.as_ref().map(integer).transpose()?;
            let offset = offset
                .as_ref()
                .map(|offset| integer(&offset.value))
                .transpose()?
                .unwrap_or(0);
            Ok((limit, offset))
        }
        Some(LimitClause::OffsetCommaLimit { offset, limit }) => {
            Ok((Some(integer(limit)?), integer(offset)?))
        }
        _ => Err::<(Option<u64>, u64), anyhow::Error>(sql_denied("不支持 LIMIT BY 或其它分页扩展")),
    }?;
    if query.fetch.is_some() && limit.is_some() {
        return Err(sql_denied("FETCH 不能与 LIMIT 混用"));
    }
    Ok((limit.or(fetch_bound(query)?), offset))
}

/// FETCH行数只能是正整数字面量。
pub(super) fn fetch_bound(query: &Query) -> Result<Option<u64>> {
    let Some(fetch) = &query.fetch else {
        return Ok(None);
    };
    if fetch.percent || fetch.with_ties {
        return Err(sql_denied("FETCH 不支持 PERCENT/WITH TIES"));
    }
    let expr = fetch
        .quantity
        .as_ref()
        .ok_or_else(|| sql_denied("FETCH 必须指定行数"))?;
    let count = integer(expr)?;
    if count == 0 {
        return Err(sql_denied("FETCH 行数必须大于零"));
    }
    Ok(Some(count))
}

pub(super) fn null_order(expr: &Expr) -> bool {
    let Expr::Subquery(query) = expr else {
        return false;
    };
    query.to_string() == "SELECT NULL"
}

/// 固定无表/无函数的纯常量子查询，不开放用户任意子查询。
pub(super) fn pagination_constant(expr: &Expr) -> bool {
    let Expr::Subquery(query) = expr else {
        return false;
    };
    matches!(
        query.to_string().as_str(),
        "SELECT TOP 1 0" | "SELECT TOP (1) 0"
    )
}

fn has_constant(expr: &Expr) -> bool {
    match expr {
        Expr::BinaryOp { left, right, .. } => has_constant(left) || has_constant(right),
        Expr::Nested(inner) => has_constant(inner),
        expr => pagination_constant(expr),
    }
}

pub(super) fn top_bound(query: &Query) -> Result<Option<u64>> {
    let SetExpr::Select(select) = query.body.as_ref() else {
        return Ok(None);
    };
    match select.top.as_ref().and_then(|top| top.quantity.as_ref()) {
        None => Ok(None),
        Some(TopQuantity::Constant(n)) => Ok(Some(*n)),
        Some(TopQuantity::Expr(expr)) => integer(expr).map(Some),
    }
}

pub(super) fn instance_type(value: &Value, instance: &str) -> String {
    if value.get("status").and_then(Value::as_i64) != Some(0) {
        return String::new();
    }
    let Some(data) = value.get("data").and_then(Value::as_array) else {
        return String::new();
    };
    let mut matching = data
        .iter()
        .filter(|item| item.get("instance_name").and_then(Value::as_str) == Some(instance));
    let Some(item) = matching.next() else {
        return String::new();
    };
    if matching.next().is_some() {
        return String::new();
    }
    item.get("db_type")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

pub(super) fn plan(
    sql: &str,
    page_size: u64,
    client_offset: u64,
    connection_limit: u64,
) -> Result<HttpQueryPagePlan> {
    validate_sql(sql)?;
    if page_size == 0 {
        return Err(sql_denied("分页大小必须大于零"));
    }
    let mut query = parse(sql)?;
    let (user_limit, base_offset) = bounds(&query)?;
    let budget = page_size.min(connection_limit);
    // 首次 LIMIT 0 仍执行原语句以取得列元数据。
    if user_limit == Some(0) && client_offset == 0 {
        return Ok(HttpQueryPagePlan {
            mode: "page".into(),
            sql: Some(sql.into()),
            reason: None,
            limit: Some(budget),
            empty: false,
        });
    }
    if user_limit.is_some_and(|limit| client_offset >= limit) {
        return Ok(HttpQueryPagePlan {
            mode: "page".into(),
            sql: None,
            reason: None,
            limit: Some(budget),
            empty: true,
        });
    }
    let offset = base_offset
        .checked_add(client_offset)
        .ok_or_else(|| sql_denied("分页偏移超过 u64 范围"))?;
    let limit = user_limit
        .map(|limit| limit - client_offset)
        .unwrap_or(budget)
        .min(budget);
    let number = |n: u64| Expr::Value(sqlparser::ast::Value::Number(n.to_string(), false).into());
    query.fetch = None;
    query.limit_clause = Some(LimitClause::LimitOffset {
        limit: Some(number(limit)),
        offset: Some(Offset {
            value: number(offset),
            rows: OffsetRows::None,
        }),
        limit_by: Vec::new(),
    });
    let sql = query.to_string();
    validate_sql(&sql)?;
    Ok(HttpQueryPagePlan {
        mode: "page".into(),
        sql: Some(sql),
        reason: None,
        limit: Some(limit),
        empty: false,
    })
}

pub(super) fn plan_mssql(
    sql: &str,
    page_size: u64,
    client_offset: u64,
    connection_limit: Option<u64>,
) -> Result<HttpQueryPagePlan> {
    validate_sql(sql)?;
    if page_size == 0 {
        return Err(sql_denied("分页大小必须大于零"));
    }
    let mut query = parse(sql)?;
    let (fetch_limit, base_offset) = bounds(&query)?;
    if matches!(
        &query.limit_clause,
        Some(LimitClause::OffsetCommaLimit { .. })
            | Some(LimitClause::LimitOffset { limit: Some(_), .. })
    ) {
        return Err(sql_denied(
            "SQL Server 请使用 TOP 或 OFFSET/FETCH，不接受 LIMIT",
        ));
    }
    let user_limit = top_bound(&query)?.or(fetch_limit);
    let budget = page_size.min(connection_limit.unwrap_or(page_size));
    if user_limit == Some(0) && client_offset == 0 {
        return Ok(HttpQueryPagePlan {
            mode: "page".into(),
            sql: Some(query.to_string()),
            reason: None,
            limit: Some(budget),
            empty: false,
        });
    }
    if user_limit.is_some_and(|n| client_offset >= n) {
        return Ok(HttpQueryPagePlan {
            mode: "page".into(),
            sql: None,
            reason: None,
            limit: Some(budget),
            empty: true,
        });
    }
    let offset = base_offset
        .checked_add(client_offset)
        .filter(|n| *n <= i64::MAX as u64)
        .ok_or_else(|| sql_denied("SQL Server 分页偏移超过 bigint 范围"))?;
    let take = user_limit
        .map(|n| n - client_offset)
        .unwrap_or(budget)
        .min(budget)
        .min(i32::MAX as u64);
    let SetExpr::Select(select) = query.body.as_mut() else {
        return Err(sql_denied("仅支持SELECT"));
    };
    select.top = None;
    let guard = Expr::BinaryOp {
        left: Box::new(Expr::Subquery(parse("SELECT TOP 1 0")?)),
        op: BinaryOperator::Eq,
        right: Box::new(Expr::Value(
            sqlparser::ast::Value::Number("0".into(), false).into(),
        )),
    };
    if !select.selection.as_ref().is_some_and(has_constant) {
        select.selection = Some(match select.selection.take() {
            Some(existing) => Expr::BinaryOp {
                left: Box::new(Expr::Nested(Box::new(existing))),
                op: BinaryOperator::And,
                right: Box::new(guard),
            },
            None => guard,
        });
    }
    let distinct = select.distinct.is_some();
    query.limit_clause = None;
    query.fetch = None;
    let no_order = query.order_by.is_none();
    let order = if no_order {
        if distinct {
            " ORDER BY 1"
        } else {
            " ORDER BY (SELECT NULL)"
        }
    } else {
        ""
    };
    // 上游用“ top ”识别是否改写整句；恒真谓词保留原结果/大小写，不在同scope混用TOP/FETCH。
    let page_sql = format!(
        "{}{order} OFFSET {offset} ROWS FETCH NEXT {take} ROWS ONLY",
        query
    );
    validate_sql(&page_sql)?;
    Ok(HttpQueryPagePlan {
        mode: "page".into(),
        sql: Some(page_sql),
        reason: no_order.then(|| {
            "原 SQL 无 ORDER BY，分页顺序可能变化；建议按唯一字段排序，各次请求不是一致性快照"
                .into()
        }),
        limit: Some(take),
        empty: false,
    })
}

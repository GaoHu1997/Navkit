//! 仅查询页原SQL结果导出；不查询表目录或构造整表SQL。
use super::{ExportOptions, ExportSink, StagedOutput, TaskControl};
use crate::{http_db::HttpDb, models::DbKind};
use anyhow::{anyhow, bail, Result};

pub(crate) async fn export(
    http: &HttpDb,
    options: &ExportOptions,
    sql: &str,
    page_size: u64,
    task_id: &str,
) -> Result<u64> {
    if !(1..=2000).contains(&page_size) {
        bail!("导出每批行数必须在1到2000之间");
    }
    if options.limit == Some(0) {
        bail!("导出最多行数必须大于零，或留空");
    }
    if !matches!(options.format.to_ascii_lowercase().as_str(), "csv" | "json") {
        bail!("Archery 查询结果只支持 CSV/JSON");
    }
    if options
        .where_clause
        .as_ref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        bail!("查询结果导出不能追加表级筛选");
    }
    super::validate_export(options)?;
    let task = TaskControl::begin(task_id)?;
    let result = export_pages(http, options, sql, page_size, &task).await;
    task.finish(&result);
    result
}

async fn export_pages(
    http: &HttpDb,
    options: &ExportOptions,
    sql: &str,
    page_size: u64,
    task: &TaskControl,
) -> Result<u64> {
    task.check()?;
    http.archery_require_query_download().await?;
    http.archery_validate_query_export(sql).await?;
    // 先校验身份/权限再创建临时文件，异常由stage回收，已有目标永不覆盖。
    let stage = StagedOutput::new(&options.file)?;
    let mut sink: Option<ExportSink> = None;
    let mut names: Option<Vec<String>> = None;
    let mut count = 0u64;
    loop {
        task.check()?;
        if options.limit.is_some_and(|limit| count >= limit) {
            break;
        }
        let take = page_size.min(
            options
                .limit
                .map(|limit| limit - count)
                .unwrap_or(page_size),
        );
        let plan = http
            .plan_query_page(sql, take, count)
            .await?
            .ok_or_else(|| anyhow!("缺少查询分页能力"))?;
        if plan.empty {
            break;
        }
        if plan.mode != "page" {
            bail!("该查询无法按页导出；未回退到全量取回");
        }
        let page_sql = plan.sql.ok_or_else(|| anyhow!("分页SQL缺失"))?;
        let limit = plan.limit.ok_or_else(|| anyhow!("分页行数回执缺失"))?;
        if limit == 0 || limit > take {
            bail!("分页行数回执无效");
        }
        // 每批复核下载许可，不缓存许可继续越权；平台查询自身继续执行库表权限/审计/脱敏。
        if count > 0 {
            http.archery_require_query_download().await?;
        }
        task.check()?;
        let rows = http.run(&options.schema, "", &page_sql).await?;
        task.check()?;
        if rows.columns.is_empty() {
            bail!("查询没有可导出的列元数据");
        }
        if rows.rows.len() as u64 > limit {
            bail!("平台返回行数超过分页预算");
        }
        if let Some(expected) = &names {
            if *expected != rows.columns {
                bail!("分批读取期间结果列发生变化；没有发布文件");
            }
        } else {
            sink = Some(ExportSink::create(
                &stage,
                &options.format.to_ascii_lowercase(),
                &DbKind::of("archery"),
                &options.schema,
                "result",
                &rows.columns,
                &[],
                &options.delimiter,
                options.has_header,
                &options.encoding,
            )?);
            names = Some(rows.columns.clone());
        }
        if rows.rows.is_empty() {
            break;
        }
        // 查询投影可能不含排序键；连续两页内容相同也可能是合法重复值，不能凭内容去重/拒绝。
        // 偏移仅按实际写入行数前进，ORDER BY唯一性和跨请求快照边界在入口明确说明。
        let mut writer = sink.take().ok_or_else(|| anyhow!("导出写入器缺失"))?;
        let written = tokio::task::spawn_blocking(move || -> Result<(ExportSink, u64)> {
            let mut written = 0;
            for chunk in rows.rows.chunks(1000) {
                written += writer.write_rows(chunk)?;
            }
            Ok((writer, written))
        })
        .await
        .map_err(|_| anyhow!("导出写入任务意外结束"))??;
        sink = Some(written.0);
        count = count
            .checked_add(written.1)
            .ok_or_else(|| anyhow!("导出行数溢出"))?;
        let bytes = stage.file_clone()?.metadata()?.len();
        task.update(
            "export",
            count,
            0,
            &format!("已写入 {count} 行，文件至少 {bytes} 字节；分批查询不构成一致性快照"),
        );
    }
    task.check()?;
    let sink = sink.ok_or_else(|| anyhow!("查询没有返回列，不能生成结果文件"))?;
    tokio::task::spawn_blocking(move || sink.finish())
        .await
        .map_err(|_| anyhow!("完成导出写入器失败"))??;
    http.archery_require_query_download().await?;
    task.check()?;
    stage.publish(|| task.check())?;
    Ok(count)
}

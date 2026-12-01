# PL-31 / RELEASE-106-001：1.0.6 发布

- 类型：发布维护；负责人：主代理；优先级：P1；状态：阻塞（原状态：验证中；GitHub token 缺少仓库 Contents 写权限）。
- 来源与授权：2026-12-01 用户要求“版本号+1，推送到 github 并触发构建，注意需要通过 github ci 检测”。以版本一致、对应提交 CI 与发布构建成功作为本次客观验收依据。
- 范围：发布当前 Archery max、SQL Server 只读元数据与补全修复；将 1.0.5 递增为 1.0.6；同步发布说明；提交并推送 main，CI 通过后推送 v1.0.6 标签，跟进发布构建。
- 非目标：不替换本机便携程序，不操作真实平台和数据，不扩大 Archery 能力；编辑器备份、代理运行目录不提交。
- 进入条件：已读取规则、工作区、文档及工作流；main 与 origin/main 一致；GitHub CLI 已认证；v1.0.6 未占用。

## 方案与风险

复用现有 CI 和 Release Build（acceptance → 五平台 build → publish），不降低检测标准。先检查当前未提交的实现及测试，保护现有改动；统一更新 package.json、package-lock.json、Cargo.toml、Cargo.lock、tauri.conf.json，pnpm 依赖未变不重生成。同步 .github/RELEASE_NOTES.md 与产品状态。无数据库迁移、无新增 UI 设计，本次复用已归档功能方案。

GitHub 事实：v1.0.5 Release Build 46553777123 及 main CI 46554085057 均失败于 UI 回归，不能记为已发布；旧日志包含连接保存测试缺少 formatError 等测试环境依赖。当前工作树已有相关测试适配，先用完整回归确认，不跳过失败项。CI 如仍失败，定位根因并在本次发布必要范围内修复；不移动已推送版本标签。发布失败可修复后重跑相同标签的工作流，产品数据无需回退。

## 验收标准

- AC-RELEASE-106-01：五份版本文件及 npm 根包锁版本统一为 1.0.6，`node tools/check-release.mjs --tag v1.0.6` 通过。
- AC-RELEASE-106-02：本地前端构建、UI 回归、与 CI 相同的 Rust 回归及文档链接检查通过；跳过项保持真实。
- AC-RELEASE-106-03：发布提交推送到 GitHub main，对应提交的 CI 三个任务全部成功。
- AC-RELEASE-106-04：v1.0.6 指向已通过 CI 的提交，发布验收、五平台构建与发布任务成功；GitHub Release 及更新清单可查询。

## 验证记录

2026-12-01，Windows main 工作树（f32dc9a + 浏览器模块等待修复）：

| 验收标准 / 检查 | 命令 / 方式 | 实际结果 |
|---|---|---|
| AC-RELEASE-106-01 | `node tools/check-release.mjs --tag v1.0.6` | 通过；五份版本文件和 npm 根包锁均为 1.0.6 |
| AC-RELEASE-106-02 / 前端 | `npm run build` | 通过；现有 chunk 大小和静态/动态 import 提示，不影响构建 |
| AC-RELEASE-106-02 / UI | `npm run test:ui` | 最终完整一轮 1588 passed / 0 failed / 2 skipped；未以单跑结果替代 |
| AC-RELEASE-106-02 / Rust | `cargo test --locked --manifest-path src-tauri/Cargo.toml --lib --test backup_roundtrip --test backup_dump_streaming --test e2e_sync_diff_incremental --test e2e_sync_regressions --test transfer_sync_acceptance -- --test-threads=1` | 库 1502 passed / 68 ignored；五组集成共 20 passed / 1 ignored；0 failed |
| AC-RELEASE-106-02 / Rust 检查 | `cargo check --manifest-path src-tauri/Cargo.toml --lib --offline` | 通过；现有未使用代码等 warnings 保留 |
| AC-RELEASE-106-02 / 文档与 diff | `python tools/check-doc-links.py`；`git -c core.whitespace=cr-at-eol diff --check` | 文档引用全部有效；diff 无空白错误 |
| AC-RELEASE-106-03/04 | 推送 main、CI、版本标签、发布构建 | 阻塞；未推送成功，未触发新一轮远端工作流，未发布 |

本地原始日志：`.tmp/release-1.0.6/ui-verified.log`、`.tmp/release-1.0.6/rust.log`、`.tmp/release-1.0.6/cargo-check.log`；这些是本次运行产物，不提交。Rust 测试重写的既有同步报告已另存临时目录，原跟踪文件恢复为本次执行前内容，避免加入时间和耗时噪声。

BUG-RELEASE-106-001 已修复并验证：连接窗口忙碌态读取 `dlg.el.contains`，三份 VM 测试的 Element 替身缺少该方法；补齐祖先遍历语义，保留原断言及生产代码，定向 181/181 和最终全量通过。旧 CI 的 HTMLElement / formatError 缺失已由本次现有改动补齐。第二轮 UI 为 1586 passed / 2 failed / 2 skipped；BUG-RELEASE-106-002 两处同名失败来自 data-grid-controls 的异步 module 脚本加载与 evaluate 竞态（ColumnSidebar 未定义），补显式等待脚本导出，最终完整回归通过。

提交 f32dc9a 已生成，但推送 main 返回 403；GitHub API 同一引用写入探测也返回 `Resource not accessible by personal access token`，服务端要求 contents=write。现有 GitHub CLI token 可读且账号对仓库有 push 权限，但 token 未获 Contents 写权限；系统凭据管理器无备用凭据，未弹出交互登录。远端仍为 a1639bd，未创建/推送 v1.0.6 标签。更新具备仓库 Contents 读写权限的登录凭据后继续 main → CI → 标签 → Release Build。完成结论合并进 PRODUCT-STATE.md 后删除本过程文件。

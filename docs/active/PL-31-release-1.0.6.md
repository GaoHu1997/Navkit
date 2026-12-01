# PL-31 / RELEASE-106-001：1.0.6 发布

- 类型：发布维护；负责人：主代理；优先级：P1；状态：验证中。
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

2026-12-01：发布身份、前端构建通过；文档链接 848 条有效。完整 UI 回归发现 BUG-RELEASE-106-001：连接窗口忙碌态读取 `dlg.el.contains`，三份 VM 测试的 Element 替身缺少该方法；补齐祖先遍历语义，保留原断言及生产代码，先定向再全量验证。旧 CI 的 HTMLElement / formatError 缺失已由本次现有改动补齐。完整 Rust 回归运行中。完成结论合并进 PRODUCT-STATE.md 后删除本过程文件。

# NavKit 文档索引

`docs/` 按工作生命周期分三条线，外加一份常驻设计输入。任何文档都必须属于其中一条。

| 目录 | 放什么 | 当前状态 |
|---|---|---|
| [`completed/`](completed/) | **只有结果**：[产品状态](completed/PRODUCT-STATE.md)，含能力矩阵、实现归档、验收状态 | 最后核对 2026-12-01：CR-ARCHERY-002 / STORY-ARCHERY-002/003 支持 max 与首期 SQL Server 只读结构；CR-ARCHERY-003修复按页取数和打开表查询，PL-33 / STORY-ARCHERY-004支持查询页CSV/JSON分批导出；BUG-ARCHERY-COMP-001 修复表/字段/schema补全；PL-34 / CR-ARCHERY-005 将双击表改为只读表数据页并统计精确总数；现场待验 ⏳；v1.0.8 已正式发布（CI 与 Release Build 成功，含 Archery 双击表只读浏览与精确总数、按页取数、打开表查询与查询结果导出；13 资产 + `navkit-win64.json` 更新清单） |
| [`active/`](active/) | 当前轮次：进行中的过程文档与证据日志 | 暂无 v1.0.8 发布任务（已发布并归档）；其余见 [active 索引](active/README.md) |
| [`planned/`](planned/) | 尚未开工的计划，含范围、非目标、进入条件 | PL-33查询结果导出及max / SQL Server 结构与补全结论已归档，现场待验边界见产品状态 |
| [`design/`](design/) | 常驻设计输入：[设计规范 DESIGN.md](design/DESIGN.md)（唯一权威）、UI 原型与设计资产索引 | 被 `src/` 源码注释按路径引用，**不搬动** |

## 从哪开始

- **想知道产品现在能做什么、做不到什么** → [`completed/PRODUCT-STATE.md`](completed/PRODUCT-STATE.md)
- **想接着干活** → [`completed/PRODUCT-STATE.md`](completed/PRODUCT-STATE.md) 的实现归档表与 §六 已知限制；新计划写进 [`planned/`](planned/)
- **想改界面** → [`design/DESIGN.md`](design/DESIGN.md)（唯一权威设计规范；已合并原界面规格表与画廊说明）
- **想开工一件没开始的事** → [`planned/`](planned/)，开工后移到 `active/`

## 维护规则

文档随代码走，规则写在 skill `.agents/skills/docs-lifecycle/SKILL.md`：

1. 计划开工 → `planned/` 移入 `active/`
2. 开发完成 → 结论并入 `completed/PRODUCT-STATE.md`（标 ✅/⏳/🚧），过程文档删除
3. 每次改代码后跑一致性闸门：

```bash
python tools/check-doc-links.py    # 结果/设计文档引用必须 0 失效
grep -rn '](<\.\./src-tauri' docs/active/*.md   # 层级必须是 ../../
npm run build
cargo check --manifest-path src-tauri/Cargo.toml --lib --offline
```

## 目录内约定

- `active/` 需要时再建 `evidence/`，存放被过程文档按行号引用的跑批日志，只增不改。
- 任务书命名沿用 `PL` 编号（已使用至 PL-33），已取消的 PL-24 / PL-26 / PL-28 保留编号不复用。
- 文档里的代码引用统一写成 `../../src-tauri/...` 或 `../../src/...`（从 `active/` 出发的仓库根相对路径）。

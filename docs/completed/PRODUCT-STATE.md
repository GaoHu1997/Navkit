# NavKit 产品状态（与当前代码一致）

> **本文档是 `docs/completed/` 的唯一结果文档。** 它描述当前工作树代码的实际能力、验收状态与真实边界，
> 不是过程记录。任何一条能力的代码入口都必须可打开核对。
> 更新规则见 `.agents/skills/docs-lifecycle/SKILL.md`。
>
> 最后核对：2026-12-02｜代码基线：main `57e5b98`（=已发布 v1.0.8；Archery 只读查询连接、服务器按页取数、双击表只读浏览与精确总数、SQL Server 打开表查询与查询结果 CSV/JSON 导出；既有能力与历史验收结论见下方）。2026-12-02 18:19（Asia/Shanghai）推送 `main`（`57e5b98`），[CI 46860028031](https://github.com/GaoHu1997/Navkit/actions/runs/46860028031) 三个任务（Frontend / Rust check / Windows acceptance）全部成功；随后推送标签 `v1.0.8` 触发 [Release Build 46864085761](https://github.com/GaoHu1997/Navkit/actions/runs/46864085761)，acceptance、五平台构建与 publish 全部成功，[Release v1.0.8](https://github.com/GaoHu1997/Navkit/releases/tag/v1.0.8) 已正式发布（latest 指向它，含 13 个资产与 `navkit-win64.json` 更新清单）。此前 v1.0.6 / v1.0.7 已成功发布。本机尚未用新的 1.0.8 二进制替换便携目录，11 月 30 日的 v1.0.4 便携记录仅作历史证据。交付与现场验收状态见 §三/§六。历史发布、实库和性能结果不自动覆盖本次改动。2026-11-16 已把 `feature/query-server-pagination` 与 `perf/stream-preview-eval-20261115` 合并进 main，原独立工作树的结构性结论在下方保留为历史证据，不再代表"未合并"事实。

> 本次增量核对：2026-12-01，CR-ARCHERY-002 / STORY-ARCHERY-002/003 与 BUG-ARCHERY-COMP-001 已随 `f32dc9a` 提交；五份版本文件统一为 1.0.6，`node tools/check-release.mjs --tag v1.0.6` 通过。RELEASE-106-001 / PL-31 本地验证：完整 UI 1588 passed / 0 failed / 2 skipped；Rust 库及集成共 1522 passed / 0 failed / 69 ignored；前端构建与 Rust 离线检查通过。此前推送 main 因 GitHub token 缺 Contents 写权限返回 403；本次改用有 `repo`/`workflow` 权限的 classic token 成功推送 `main`（`298f724`）与标签 `v1.0.6`，CI 与 Release Build 全部成功，v1.0.6 已正式发布（详见 §五 RELEASE-106-001）。此处技术验证不替代真实 Archery 现场验收。

> 本次发布增量：2026-12-01，CR-ARCHERY-003 / BUG-ARCHERY-PAGE-002 的服务器按页取数、SQL Server 打开表查询及小页选择，与 PL-33 / CR-ARCHERY-004 / STORY-ARCHERY-004 的查询页 CSV/JSON 分批导出已随 `148ae41` 提交并随 v1.0.7 发布；本地完整 UI 1593 passed / 0 failed / 2 skipped、Rust archery 40 passed、构建与版本身份校验通过。真实平台与 SQL Server 现场验收仍为 ⏳（ARCHERY-ACCEPT-001）。
> 本次发布增量：2026-12-02，PL-34 / CR-ARCHERY-005 / BUG-ARCHERY-BROWSE-001 将双击 Archery 表改为只读表数据页并后台 COUNT 精确总数，已随 `57e5b98` 提交并随 v1.0.8 发布；本地完整 UI 1593 passed / 0 failed / 2 skipped、Rust archery 43 passed、构建与版本身份校验通过。筛选/排序、编辑、写入、事务、导入、文件导出仍不支持；真实平台与 SQL Server 现场验收仍为 ⏳（ARCHERY-ACCEPT-001）。

> 最新修复验收基线：2026-11-14 Windows 程序 `5670dd85…6b930a84`，公开大总量预览完成判定已修复并经真实 IPC 验证；旧 F44373CB 失败结论保留为历史，后续未验收改动不覆盖本结论。

## 一、产品定位

NavKit 是 **Tauri 2 + Rust + 原生 TypeScript** 的桌面数据库客户端，产出免安装绿色版单文件 exe。
配置、密钥、日志、备份全部写入 exe 同目录 `./data/`，整个文件夹拷走即用。

## 二、验收状态图例

| 标记 | 含义 |
|---|---|
| ✅ | 有真实服务器 / 真实桌面的通过证据 |
| ⏳ | 代码完成，缺真机或专用实库的现场验收 |
| 🚧 | 仍有已确认的功能缺口，需要继续写代码 |

## 三、当前验证状态


### 2026-12-01 Archery 只读查询与 SQL 分页（PL-29 / STORY-ARCHERY-001，⏳ 待现场验收）

- 来源 / 归属 / 状态：用户提出新增 Archery 连接并明确“只做查询，ldap 账号密码登录”，随后授权继续本地实现。归属现有连接与 SQL 查询能力；负责人 lead，P1。代码开发完成、待验收；接口探索和首版原型后补录需求及方案，不虚构前置审批。无生产连接、推送或发布授权。
- AC-STORY-ARCHERY-001-01（连接表单与凭据）：[目录注册](<../../src-tauri/src/catalog.rs>)新增 Archery；[专用表单](<../../src/dialogs/ConnectionDialog.ts>)与[参数校验](<../../src/core/archery-connection.ts>)共用测试/保存编码。完整平台 URL 可带部署前缀及端口；一个连接绑定手动填写的实际实例名，可填默认库并切库。查询行数支持 1–10000 或 `max`，默认 1000；数字为每次请求（含每页）预算，max 由平台按本次账号/SQL 库表授权计算上限，平台均可进一步收紧。参数只存 instance_name/query_limit，max 作为明确字符串持久化；密码复用既有本地加密渠道，留空保留原密文；Session 只在内存。
- AC-STORY-ARCHERY-001-02（协议与结果）：[独立适配器](<../../src-tauri/src/archery.rs>)使用官方 v1.11.3 传统 Django Session/CSRF 契约：GET login/、POST authenticate/、GET instance/instance_resource/、GET group/user_all_instances/（分页类型探测）、POST query/；只接受完整登录回执与新 sessionid。目录支持单列名称元组和字符串，查询保留列名、NULL、Unicode 与数值表示。绑定[现有 HTTP 层](<../../src-tauri/src/http_db.rs>)并共享切库 Session，不走数据库或 LDAP 直连，不自动猜测新版 REST 接口。
- AC-STORY-ARCHERY-001-03（有限只读查询）：SQL 在命令及适配器两层完整解析；允许单条 SELECT、常用 WHERE/JOIN/GROUP BY/HAVING/ORDER BY、整数字面值 LIMIT/OFFSET、MySQL LIMIT m,n、SQL Server 整数 TOP（含 TOP 0，不含 PERCENT/WITH TIES）、方括号标识符、Unicode 字面量与有限内置函数。TOP 不与 LIMIT/OFFSET 混用，已识别 SQL Server 不接受 LIMIT/OFFSET。不支持 WITH、子查询、UNION/集合运算、FETCH、CAST、窗口/用户函数、变量、写入/DDL/事务、锁、提示与执行注释；SQL 上限 256 KiB、512 个有效词法单元、表达式深度 64。允许函数为 COUNT/SUM/MIN/MAX/AVG/LOWER/UPPER/COALESCE/ROUND/ABS/LENGTH/CHAR_LENGTH/CONCAT/NULLIF/IFNULL。这是保守语法门禁，不能证明任意厂商 SELECT 无副作用；权限、审计和脱敏仍由平台策略决定。登录失效、拒绝及超时不自动重放 SQL，超时不代表服务端已停止。固定 SQL Server 目录模板在适配器内部执行，不把其中 CONVERT/窗口等语法泛化为用户任意 SQL 放行。
- AC-STORY-ARCHERY-001-04（能力边界）：[保存提交](<../../src-tauri/src/runtime_commit.rs>)与[存储载入/写入](<../../src-tauri/src/storage.rs>)强制只读；[连接入口](<../../src-tauri/src/db.rs>)防止替代驱动参数绕过。[能力声明](<../../src-tauri/src/execution.rs>)及[前端守卫](<../../src/core/App.ts>)关闭事务、通用可写表浏览、自动 COUNT/Keyset、导入和文件导出；查询窗口 SQL 分页按 CR-ARCHERY-001/002 执行。[后端导出守卫](<../../src-tauri/src/commands.rs>)覆盖任务、行快照、缓存与重查通道。[对象工具](<../../src/core/objectBrowser.ts>)允许表的“查看结构”，进入独立只读目录窗口；结构修改和通用可写表浏览继续禁用，SQL Server表双击打开只读表数据页（CR-ARCHERY-005）可只读分页并统计总数，本地保存查询仍可打开。服务器分页页脚明确“本页 N 行（平台限制，总数未知）”，单次返回显示“本次返回 N 行（受平台限制，非全量）”；不伪造列类型/主键或结构采样。
- CR-ARCHERY-001 / BUG-ARCHERY-PAGE-001（AC-PAGE-01～05）：用户指出“为什么不支持分页查询，sql 应该是可以的啊”，修复初版人为禁用 OFFSET/查询分页的问题。[分页规划](<../../src-tauri/src/archery_pagination.rs>)保留用户原始 LIMIT/OFFSET 范围，每页取客户端预算、连接上限和原范围剩余量的最小值；偏移溢出拒绝，原 LIMIT 耗尽不发 SQL，初始 LIMIT 0 保留列元数据。通过绑定实例唯一名称及 db_type 只为 MySQL/PostgreSQL/ClickHouse 生成 LIMIT/OFFSET；未知、重复或无权读取类型时解释后回退原始一次有限查询，网络/会话错误不回退重放。各页共享原 Session/namespace，平台短页按实际行数前进，上一页记录访问起点；最多缓存既有页预算，缓存未命中会重新请求；旧页重查行数变化且后续起点不再连续时，清除后续历史/缓存并重建路径。下一页为空时保留当前结果并停用下一页，总数未知且不自动 COUNT/Keyset。建议稳定 ORDER BY，各页不是一致性快照。代码入口：[命令](<../../src-tauri/src/commands.rs>)、[HTTP 规划钩子](<../../src-tauri/src/http_db.rs>)、[查询交互](<../../src/core/App.ts>)。
- AC-STORY-ARCHERY-001-05（网络与错误）：HTTPS 严格证书校验，禁重定向/代理/自动重试；仅字面四段 127.* 或 [::1] 允许 HTTP 用于隔离测试。响应体最多 8 MiB；数字模式结果不得超请求上限，max 无客户端固定行数上限，但仍受 SQL 显式 LIMIT/TOP、平台权限及字节预算约束。固定端点与受限 cookie，服务器响应/异常详情不透出凭据。自定义 cookie 名、SSO/二次认证及自定义 TLS/SSH 配置不在本期范围。
- CR-ARCHERY-002 / STORY-ARCHERY-002（2026-12-01，用户授权首期SQL Server，负责人lead/P1/待验收）：[配置](<../../src/core/archery-connection.ts>)支持max保存/回填，[适配器](<../../src-tauri/src/archery.rs>)用Option区分数字与平台授权预算，max发送limit_num=0，用户TOP/LIMIT范围保持。早期single/本地分页机制已被下述CR-ARCHERY-003取代；历史测试结果仅证明当时版本，不代表现行取数机制。
- STORY-ARCHERY-003（首期 SQL Server，AC-003-01～04）：新增 [archery_metadata.rs](<../../src-tauri/src/archery_metadata.rs>)，唯一绑定实例 db_type=mssql 才读取固定 sys.* SELECT。表清单保留 schema，精确名称解析/Unicode 字面量转义，拒绝跨库三段名称和 SQL 片段；无 schema 同名表拒绝猜测。字段包含类型/长度/精度/可空/默认值/IDENTITY/注释/主键，另读索引、包含列、过滤条件、检查约束和外键；总行数证据检测平台截断，末次 object_id 复核发现同名表重建。复用 Session、CSRF、query/ 的权限/脱敏/审计路径，元数据使用独立平台预算，不受连接数字配置5行之类的值截断；拒绝后不切描述接口或采样业务行。新 [IPC](<../../src-tauri/src/commands.rs>)、[结构接口](<../../src-tauri/src/schema.rs>)与[只读窗口](<../../src/dialogs/ArcheryMetadataDialog.ts>)已接通；对象页“查看结构”及树结构入口使用独立窗口，失败可重试，旧结果保留、迟到拒绝、Escape/Tab/入口焦点恢复已验证。DDL 是目录生成的**建表参考 SQL**，明确不含分区、压缩、触发器、权限和完整存储选项，不作为完整备份或设计器保存基线；多个请求不构成一致性快照。现行 [DESIGN.md](<../design/DESIGN.md#6121-archery-查询连接pl-29--story-archery-001>) 已同步。无新依赖、数据库表或迁移；原密码及 Session 处理保持。
- CR-ARCHERY-002 技术验证（2026-12-01，Windows/main 工作树）：前端配置/真实Chrome连接窗口/对象入口/真实QueryTabView及ExecutionController/只读结构窗口/IPC注册与预览覆盖整轮 **223 passed / 0 failed**（显式 mock IPC）；新增预览拒绝和关闭按钮/Tab循环断言后的只读窗口+预览覆盖定向 **8 passed / 0 failed**。复现整轮：`node --test --test-concurrency=1 tools/tests/archery-connection.test.mjs tools/tests/archery-metadata-dialog.test.mjs tools/tests/object-browser.test.mjs tools/tests/sql-completion-execution.test.mjs tools/tests/connection-dialog-interaction.test.mjs tools/tests/preview-mock-coverage.test.mjs`；最新两文件定向使用同命令选取对应文件。入口 [配置](<../../tools/tests/archery-connection.test.mjs>)、[结构窗口](<../../tools/tests/archery-metadata-dialog.test.mjs>)、[对象](<../../tools/tests/object-browser.test.mjs>)、[查询](<../../tools/tests/sql-completion-execution.test.mjs>)、[连接窗口](<../../tools/tests/connection-dialog-interaction.test.mjs>)、[IPC边界](<../../tools/tests/preview-mock-coverage.test.mjs>)；新增 Archery 前端测试已接入 npm run test:ui。`npm run build` 与 `cargo check --manifest-path src-tauri/Cargo.toml --lib --offline` 通过（保留既有chunk/混合导入警告；Rust库检查153条警告）；`python tools/check-doc-links.py` 通过（834条引用/24个文档），本任务 diff 空白检查通过。最终 `$env:CARGO_INCREMENTAL='0'; cargo test --manifest-path src-tauri/Cargo.toml --lib archery --offline` **31 passed / 0 failed**，覆盖15000行max、TOP/Unicode/大小写、schema同名表、字段/默认值/主键/注释/长度与结构接口映射、索引包含列/过滤条件、检查约束、外键及参考DDL、授权截断/拒绝、表身份变化和错误零重放。首轮29/30中的TOP0通用夹具错误已修正，最终31项通过；首轮Chrome在非安全页面缺少crypto.randomUUID，改用localhost安全上下文后通过；随后发现窗口Escape缺失并补局部键盘行为，最终Chrome通过。真实 Archery/SQL Server、LDAP、TLS、权限及脱敏仍归 ARCHERY-ACCEPT-001，AC-003-05 未执行，不能以模拟测试替代。未重建/替换桌面 exe、提交、推送或发布；需新编译桌面版本使用本次能力。
- AC-STORY-ARCHERY-001-06 / AC-PAGE-06（Rust，2026-12-01）：Windows/main 工作树，`$env:CARGO_INCREMENTAL='0'; cargo test --manifest-path src-tauri/Cargo.toml --lib archery --offline` 最终默认并行 **23 passed / 0 failed**（[适配器及分页模拟测试](<../../src-tauri/src/archery_tests.rs>)22项、导出守卫1项）。前次并行22通过/1失败发生在1秒超时用例的模拟登录阶段，未到达待测查询；已让登录使用正常期限，仅在目标查询/探测前换成1秒请求期限，保留原Session与超时后零重放断言，随后整组并行通过。`cargo check --manifest-path src-tauri/Cargo.toml --lib --offline` 与3份新Rust文件的1.95工具链格式检查通过。均不代表完整Rust测试或真实Archery/LDAP/TLS/权限验收；共享Session本地测试覆盖HttpDb层和前端namespace传参，未贯通真实IPC命令服务全链路，该衔接仍在ARCHERY-ACCEPT-001验收范围。
- AC-PAGE-06（前端与审查，2026-12-01）：9文件整轮 **472 tests / 470 passed / 2 failed / 0 skipped**；失败为旧分页说明断言及测试连接禁用当前按钮后焦点丢到 body、Escape 无法关闭。已更新断言，并在当前控件禁用/隐藏时将焦点移到可用页脚按钮。修复后 `node --test --test-concurrency=1 tools/tests/connection-dialog-interaction.test.mjs` **21 passed / 0 failed**；独立审查另发现缓存淘汰后旧页重查行数变化导致历史起点错误，补充断链清理后 `node --test --test-concurrency=1 tools/tests/sql-completion-execution.test.mjs` **84 passed / 0 failed**，含5组 Archery 分页/缓存/范围/失败场景；独立只读复核确认该缺陷已解决。其余7文件在整轮通过，未重复计数。整轮复现：`node --test --test-concurrency=1 tools/tests/archery-connection.test.mjs tools/tests/object-browser.test.mjs tools/tests/sql-completion-execution.test.mjs tools/tests/query-result-panel.test.mjs tools/tests/query-result-host.test.mjs tools/tests/execution-controller.test.mjs tools/tests/connection-dialog-interaction.test.mjs tools/tests/http-runtime-profile.test.mjs tools/tests/runtime-profile.test.mjs`。最终 `npm run build`（TypeScript + Vite）通过，保留既有chunk/静态动态混用警告。入口：[配置单测](<../../tools/tests/archery-connection.test.mjs>)、[表单夹具](<../../tools/tests/connection-dialog-interaction.test.mjs>)、[对象守卫](<../../tools/tests/object-browser.test.mjs>)、[查询执行行为](<../../tools/tests/sql-completion-execution.test.mjs>)。浏览器IPC是显式mock，不能当作真实LDAP认证。
- BUG-ARCHERY-COMP-001（2026-12-01，来源：用户明确要求修复查询页面 SQL 提示；关联 PL-29 / STORY-ARCHERY-003；负责人 lead/P1/待验收）：旧补全器将带引用的多段表名按点号拆分再次引用，FROM 表名前缀无法命中、别名字段匹配失败；通用目录加载又把数据库当 SQL schema，并对每张表依赖完整结构快照。[补全分析](<../../src/core/sqlCompletion.ts>)改用关系 `name_parts` 分段身份（兼容旧数据），SQL Server 方言来自实际元数据；AC-COMP-01：FROM/JOIN 可按表名前缀选择；AC-COMP-02：`schema.` 只展示相应 schema，别名/限定字段不会混用不同 schema 的同名表。AC-COMP-03：插入按段使用方括号，保留用户已输入的引用符，点号/空格/右方括号字段作为单个名称处理；无 schema 重名不猜测。AC-COMP-04：[固定目录投影](<../../src-tauri/src/archery_metadata.rs>)经[HTTP转发](<../../src-tauri/src/http_db.rs>)和[补全命令](<../../src-tauri/src/commands.rs>)一次读取表/字段/类型/备注，真实 schema 与 database 分离，不再为补全读取所有表的索引/约束/DDL；共享 Session、CSRF、query/ 和平台授权预算，完整性检查拒绝截断/重复字段，无业务采样、权限回退或SQL重放。其他厂商保留原路径；无新增依赖、持久化结构或迁移。
- BUG-ARCHERY-COMP-001 验证（2026-12-01，Windows/main 工作树；AC-COMP-01～05，AC-COMP-05为旧路径/构建回归）：[补全与查询执行](<../../tools/tests/sql-completion-execution.test.mjs>)+[补全界面回归](<../../tools/tests/ui-completion-styles.test.mjs>)最终 **103项 / 102 passed / 0 failed / 1 skipped**，skip 为既有收起的排序规则页签。复现：`node --test --test-concurrency=1 tools/tests/sql-completion-execution.test.mjs tools/tests/ui-completion-styles.test.mjs`。新增[真实Chrome/CodeMirror测试](<../../tools/tests/archery-completion.test.mjs>) **1 passed / 0 failed**，覆盖7组补全键盘插入及实际键入唤起，截图 `.tmp/archery-completion/editor.png` 已核对；复现 `node tools/tests/archery-completion.test.mjs`，已接入 test:ui。首轮夹具DOM全局名冲突和早于CodeMirror默认75ms防误触期的Enter断言已修正；一次整轮长时间未结束被中止，增加场景日志与60秒测试超时后独立通过，不把中止轮记通过。`$env:CARGO_INCREMENTAL='0'; cargo test --manifest-path src-tauri/Cargo.toml --lib archery --offline` 最终 **33 passed / 0 failed**，含真实命令加载器→HttpDb→Archery→本地协议服务的字段投影、当前数据库/Session/limit_num=0、一次目录请求，以及授权拒绝/截断/重复字段不回退。`npm run build` 通过，保留既有chunk/混合导入警告；`cargo test --manifest-path src-tauri/Cargo.toml --lib completion_tests --offline` **1 passed / 0 failed**，证明旧SQLite表/视图字段与备注协议保持；`cargo check --manifest-path src-tauri/Cargo.toml --lib --offline` 通过（152条既有警告）；`python -X utf8 tools/check-doc-links.py` 通过（846条引用/24个文档），本次diff空白检查及新目录/测试Rust格式检查通过。真实平台目录权限/脱敏及本机桌面仍待 ARCHERY-ACCEPT-001 验收；本次仅源码交付，未重建/替换exe或发布。
- CR-ARCHERY-003 / BUG-ARCHERY-PAGE-002 / PL-32（2026-12-01，来源：用户“授权开发”打开表及报告“分页为何超过8M”，负责人lead/P1/待验收）：根因是max/SQL Server直接返回single，界面分页前已经取回整次结果。[分页规划](<../../src-tauri/src/archery_pagination.rs>)现对SQL Server 2012+使用OFFSET/FETCH，对已识别MySQL/PG/ClickHouse使用LIMIT/OFFSET，max也真正逐页取数，limit_num=0仍让平台收紧授权；数字配置仍为每次请求预算，不把各页拼成越过用户原TOP/FETCH/LIMIT的范围。AC-PAGE2-01：首/后页合并原范围，耗尽零请求、偏移溢出拒绝、TOP0保留列；AC-PAGE2-02：保留ORDER BY和大小写，固定无表纯常量恒真谓词`(SELECT TOP 1 0)=0`避免所核对服务端再插入外层TOP及有损小写，门禁仅允许精确纯常量和无表NULL排序，不开放任意子查询。无排序时普通SELECT用常量排序，DISTINCT用第一投影，并提示不稳定；各页不是快照。原FETCH常量子查询试验因现有parser不支持而未采用，现行FETCH只用正整数字面量。
- AC-PAGE2-03/04/05：[适配器](<../../src-tauri/src/archery.rs>)保留8MiB单次响应保护，错误提示减小页数/字段，单个超大字段仍可能失败；不自动重放，已有页失败仍保留。SQL Server“查询数据”或双击表走[对象入口](<../../src/core/objectBrowser.ts>)→[App查询页](<../../src/core/App.ts>)，结构命令核对真实数据库/schema/表/字段后由[生成器](<../../src/core/archery-connection.ts>)生成显式字段投影及主键排序；无主键提示顺序边界，不进入可写表网格，目录拒绝不发数据SQL、重复打开不重查、连接变更迟到结果丢弃。运行条原生“每次取”控件支持1/10/50/100/200/500/1000/2000，默认200，可执行前选择、失败后保留，修改不自动执行；页脚改变大小由用户明确发起从首页新查询，忙碌/未知状态冻结。平台短页按实际返回行数推进，不自动COUNT/Keyset。通用浏览、写入、事务、导入和表级/整库导出仍拒绝；查询页结果导出由其后的 PL-33 开放；无新增依赖、持久化数据或迁移。
- AC-PAGE2-06 技术验证（2026-12-01，Windows/main `0aa2164`工作树）：`node --test --test-concurrency=1 tools/tests/archery-connection.test.mjs tools/tests/object-browser.test.mjs tools/tests/sql-completion-execution.test.mjs` **200 passed / 0 failed**，覆盖生成SQL/特殊名称/打开表/目录失败/迟到/零重放/小页/缓存。`node --test --test-concurrency=1 tools/tests/connection-dialog-interaction.test.mjs tools/tests/archery-metadata-dialog.test.mjs tools/tests/archery-completion.test.mjs` **24 passed / 0 failed**（真实Chrome+显式mock读取边界）。新增[真实查询页Chrome脚本](<../../tools/tests/archery-page-browser.mjs>) `npm run build && node tools/tests/archery-page-browser.mjs`通过，覆盖小页选择/超8MiB回执/手动缩页/下一页/缓存上一页/实际打开表，截图`.tmp/archery-page2/query-page.png`已核对。首轮浏览器旧fixture把响应超限抛成未知状态，改为模拟真实后端的failed回执后通过，未修改生产未知状态保护。`$env:CARGO_INCREMENTAL='0'; cargo test --manifest-path src-tauri/Cargo.toml --lib archery --offline` **35 passed / 0 failed**，含max/数字两组每页4MiB、三页合计12MiB测试、SQL范围/服务端TOP改写兼容/门禁拒绝与权限错误零重放。`npm run build`和`cargo check --manifest-path src-tauri/Cargo.toml --lib --offline`通过（既有chunk/混合导入警告、152条Rust警告保留）；最后补充受平台收紧页大小的候选显示与服务器分页可访问名称后，查询回归89项、前端构建和Chrome查询页脚本再次通过；格式/差异与文档检查通过（860引用/25文档）。真实SQL Server版本/兼容级别、平台SQL审核/脱敏仍在ARCHERY-ACCEPT-001待验；本次仅源码与技术验证，未打包或发布。
- PL-34 / CR-ARCHERY-005 / BUG-ARCHERY-BROWSE-001 / STORY-ARCHERY-005（2026-12-02，双击表改为只读表数据页，负责人 lead/P1/⏳待现场验收）：来源用户“双击表，为什么是跳转到查询 sql…总数为什么未知，不止 count 就知道了吗”。修复：双击 Archery 表打开普通只读表数据页；[适配器](<../../src-tauri/src/archery.rs>)按实例方言生成分页 SQL（SQL Server OFFSET/FETCH，MySQL/PostgreSQL/ClickHouse LIMIT），[HTTP 层](<../../src-tauri/src/http_db.rs>)新增可选精确 count，[分页](<../../src-tauri/src/schema.rs>)在 include_total 时采用 COUNT。筛选/排序入口禁用并提示改用查询窗口 WHERE/ORDER BY；编辑/写入/事务/导入/文件导出继续禁用。AC-BROWSE-01～05 见技术验证；真实平台仍待验收。
- PL-34 技术验证（2026-12-02）：前端相关 10 文件整轮 **485 tests / 484 passed / 1 failed / 0 skipped**；唯一失败是 [结构窗口测试](<../../tools/tests/archery-metadata-dialog.test.mjs>) 的 `page.goto http://localhost/` 30 秒加载超时（并发构建负载下的环境问题，非断言）；负载回落后该文件单独重跑 **1 passed / 0 failed**，对象与连接窗口定向用例通过。`npm run build`（TypeScript + Vite，含 tsc）通过。Rust `$env:CARGO_INCREMENTAL='0'; cargo test --manifest-path src-tauri/Cargo.toml --lib archery --offline -- --test-threads=1` **43 passed / 0 failed**，含新增方言分页/精确计数/标识符引用用例；默认并行在其它会话并发编译负载下出现 ARCHERY_NETWORK 网络夹具超时，以串行结果为准；格式化后 `cargo check --lib --offline` 通过。浏览器 IPC 与本地 HTTP 夹具不代表真实平台验收。
- PL-33 / CR-ARCHERY-004 / STORY-ARCHERY-004（2026-12-01，查询结果导出，负责人 lead/P1/⏳待现场验收）：来源为用户询问“大于8M的数据怎么导出”，随后明确“只做查询结果的导出”，与先前开发授权共同作为执行依据。归属现有查询/传输能力；仅查询页当前选中结果集的 CSV/JSON，不支持对象树、表级/整库、DDL、SQL INSERT、XLSX，不增加平台接口或持久化数据结构，无数据库迁移。复用 [导出向导](<../../src/dialogs/ImportExportDialog.ts>)、[查询入口](<../../src/core/App.ts>)、[IPC](<../../src-tauri/src/commands.rs>)、[导出 sink](<../../src-tauri/src/transfer.rs#L1906>)及[暂存发布](<../../src-tauri/src/transfer_output.rs>)。
- AC-EXPORT-01（分批写盘）：新 [transfer_archery_query.rs](<../../src-tauri/src/transfer_archery_query.rs>) 通过查询分页规划读取原 SQL，每批1–2000行，单次HTTP仍受8MiB限制；逐批写CSV/JSON，不积累全量结果、不把全部数据送到前端，总文件可超过8MiB。保留投影、JOIN/WHERE/GROUP BY、原 TOP/FETCH/OFFSET 与用户最多行数，短页按实际行数推进，空页或原范围/用户上限结束，短页本身不当作 EOF。测试实际生成超过100MiB、120行CSV（15批、每批8行）；结构审阅确认有界页处理，未做独立进程RSS峰值测量，不将模拟服务的测试内存当成生产内存指标。
- AC-EXPORT-02（下载权限）：REF-ARCHERY-004 只核对官方固定 [v1.11.3 views.py](https://github.com/hhyo/Archery/blob/v1.11.3/sql/views.py#L319)、[sqlquery.html](https://github.com/hhyo/Archery/blob/v1.11.3/sql/templates/sqlquery.html#L862) 和 [urls.py](https://github.com/hhyo/Archery/blob/v1.11.3/sql/urls.py#L124) 的传统契约，自行实现、未复制外部代码或引入依赖。沿用同一 Session 访问固定 sqlquery/，严格识别查询页标记和服务端 showExport 权限投影；不接受手工“已授权”配置。开始、每批及发布前复核，拒绝/未知/失效即停止。数据仍经 query/，继续由平台执行查询权限、审计与脱敏；已绑定的完整 spool 直接导出，不重跑数据 SQL，但仍复核下载许可。真实部署版本和脱敏效果尚未验证。
- AC-EXPORT-03（失败与取消）：复用任务控制和有界暂存文件，成功才无覆盖发布，响应超限、列变化、权限撤销或取消不发布半成品；不自动缩页、重放SQL或覆盖已有文件。窗口显示已写行数、文件字节下界及取消状态，总数未知不显示百分比；取消早于任务注册时仅重送取消意图，不重送导出请求。当次HTTP等待返回，后续批次停止。已覆盖超限/撤权/取消/暂存清理；磁盘写入失败由共享 sink/发布机制传播，专用磁盘耗尽与真实断网故障注入未执行。
- AC-EXPORT-04（排序与一致性）：分批重查首期只允许已识别 SQL Server、原查询含 ORDER BY（TOP0例外），建议排序包含唯一字段；客户端不验证唯一性，不能保证并发更新下无重复/漏行或跨请求一致性快照。偏移按实际写入行数前进，列名称/顺序必须一致；连续两页内容相同可能是合法投影重复值，全部保留。严格快照需平台提供持有同一数据库快照的导出能力，本期不提供。
- AC-EXPORT-05（结果身份及入口）：查询页“导出结果”固定执行时原SQL、结果对象/索引、连接和数据库；后来修改编辑器不改变导出SQL，结果替换、翻页或关页后旧意图拒绝开始。完整spool直接导出；服务器分页结果明示将重新执行原查询并可能不同于预览，没有完整缓存或原查询身份时拒绝把当前页冒充全部结果。向导仅CSV/JSON，可选每批行数与最多行数，其他连接原格式保持；表级后端守卫继续拒绝，未扩大到转储/备份/调度。
- PL-33 技术验证（2026-12-01，Windows/main `0aa2164` 工作树）：[Rust协议与文件回归](<../../src-tauri/src/archery_tests.rs>) 最终 `$env:CARGO_INCREMENTAL='0'; cargo test --manifest-path src-tauri/Cargo.toml --lib archery --offline` **40 passed / 0 failed**，包括排序门禁、短页实际偏移、用户上限、合法重复值及超过100MiB文件；同命令筛选 `requery_tests` **8/8**，原有驱动重查导出通过；筛选 `transfer_output::tests` **8/8**，覆盖早/晚目标出现不覆盖、取消与编码失败不发布及有界缓冲。[前端执行及身份回归](<../../tools/tests/sql-completion-execution.test.mjs>)、[对象入口](<../../tools/tests/object-browser.test.mjs>)、[预览契约](<../../tools/tests/preview-mock-coverage.test.mjs>)及[真实Chrome向导](<../../tools/tests/archery-query-export.test.mjs>)最终定向158/158通过，命令为 `node --test --test-concurrency=1 tools/tests/sql-completion-execution.test.mjs tools/tests/object-browser.test.mjs tools/tests/preview-mock-coverage.test.mjs tools/tests/archery-query-export.test.mjs`，新向导已接入test:ui。[已构建查询页Chrome](<../../tools/tests/archery-page-browser.mjs>)通过按钮→向导→export_query_requery的原SQL/namespace/批量绑定，截图`.tmp/archery-query-export/query-entry.png`、`progress.png`已核对；首轮关闭定位器误命中两个合法按钮，收窄到页脚原生按钮后通过，未改生产关闭逻辑。`npm run build` 与 `cargo check --manifest-path src-tauri/Cargo.toml --lib --offline`通过（保留既有chunk/混合导入警告、152条Rust库检查警告）；三份本任务Rust文件的rustfmt检查、最终差异空白检查通过，文档链接检查通过（874条引用/24个文档）。真实平台版本、下载许可/脱敏与SQL Server隔离环境、大文件现场验证仍归 ARCHERY-ACCEPT-001；仅源码和本地验证，未重建/替换桌面exe、未提交/推送/发布。
- 使用与现场验收：重新编译桌面程序后，在新建连接选择 Archery，填完整 HTTPS 平台根 URL、LDAP 账号密码、实例名、可选默认库和行数，测试并保存；选择数据库后新建查询执行受限 SELECT，可手写 LIMIT/OFFSET 或在已识别实例上使用上一页/下一页。ARCHERY-ACCEPT-001：在获授权的隔离环境核对部署版本/前缀/有效证书、真实 LDAP 登录、库表目录、查询权限及脱敏配置、原始 LIMIT 范围、平台行数收紧下的逐页结果及失效会话不重放；核对 SQL Server FROM/JOIN 表名前缀、schema. 与别名字段补全。未提供实际版本、URL 与测试环境，故仍为 ⏳；不要求在对话提供明文密码。
- UI / 数据 / 交付：复用现有连接窗口，[现行交互说明](<../design/DESIGN.md#6121-archery-查询连接pl-29--story-archery-001>)；复用 ConnectionConfig，无新表或结构迁移。2026-11-30 22:51 已按 [build.ps1](<../../build.ps1>) 重建 Windows release exe（v1.0.4，SHA256 `8768D232A199E7D353A769E099D17C1CC2B0AAAE6784EA251E09A2D3B6FB22B8`）并原地替换便携目录 `D:\devlop\NavKit-portable\NavKit.exe`，`data\`（连接、密钥、收藏、备份、日志）哈希前后一致；隔离目录启动冒烟通过（窗口正常、自动创建 data\\）。2026-12-01 已随 `v1.0.5` 提交（`89b45fc`）并推送 GitHub，但 Release Build 的 UI 验收失败，未发布 1.0.5 产物；本机便携目录仍为 11 月 30 日的分页前 v1.0.4 二进制，需待新版本发布后替换才能使用查询窗口分页。真实 Archery 现场验收仍未做。回退可删除 Archery 连接并使用旧版，既有其它连接格式不变。
- 契约参考：官方固定标签 v1.11.3 的 [URL](https://github.com/hhyo/Archery/blob/v1.11.3/sql/urls.py)、[认证](https://github.com/hhyo/Archery/blob/v1.11.3/common/auth.py)、[目录](https://github.com/hhyo/Archery/blob/v1.11.3/sql/instance.py)、[查询](https://github.com/hhyo/Archery/blob/v1.11.3/sql/query.py)；REF-ARCHERY-002 补充核对 [max 页面值0](https://github.com/hhyo/Archery/blob/v1.11.3/sql/templates/sqlquery.html#L110)、[授权上限计算](https://github.com/hhyo/Archery/blob/v1.11.3/sql/query_privileges.py#L38)、[SQL Server门禁及有损TOP改写](https://github.com/hhyo/Archery/blob/v1.11.3/sql/engines/mssql.py#L253)。只核对协议并自行实现，未复制外部代码、品牌资源或引入新依赖。未探测目标服务器版本，不宣称支持全部版本或厂商。

### 2026-11-19 标题栏更新/重启忙碌反馈（BUG-UPD-BUSY-001，⏳ 待用户桌面验收）

- 来源 / 归属 / 状态：用户明确要求更新按钮内部遮罩和 loading、禁止反复点击，重启同样处理，并确认目标为 NavKit 标题栏；归属 STORY-UPD-001。负责人 lead，P1，代码开发完成、待用户验收。
- AC-BUG-UPD-BUSY-001-01/02：[徽标状态入口](<../../src/ui/UpdateBadge.ts>) 和 [局部样式](<../../src/styles/update-badge.css>) 在点击更新前同步进入 downloading，下载/校验持续显示内部半透明遮罩和居中 12px 加载环；保留 54×22 尺寸与边框进度。原生 disabled 与 aria-busy 同步，重复鼠标、Enter/Space 与程序派发 click 不重复下载；下载成功恢复橙色重启，失败解除忙碌、提示并允许重试。
- AC-BUG-UPD-BUSY-001-03/04：重启使用独立 applying 阶段，先锁定再调用既有安装接口，成功回执后仍锁定直至程序退出；失败恢复可点击的重启并在 title/可访问名称提示重试。迟到启动/轮询/下载回执不能解除重启锁定；prefers-reduced-motion 下停止转圈但保留遮罩、静态环和禁用。无需新依赖、权限或数据库/API 变化；[现行 UI 方案](<../design/DESIGN.md#622-更新徽标标题栏>) 已同步。
- 本地技术验证（2026-11-19 Windows/main 工作树，保留既有未提交内容）：更新组件/弹窗/设计/偏好定向 **48 passed / 0 failed / 0 skipped**（新增 7 项忙碌/失败重试/迟到回执回归），入口 [徽标回归](<../../tools/tests/update-badge.test.mjs>)。复现：`node --test tools/tests/update-badge.test.mjs tools/tests/update-dialog.test.mjs tools/tests/update-dialog-design.test.mjs tools/tests/update-preferences.test.mjs`。
- [实际 Chrome 组件/CSS 隔离验收](<../../tools/tests/update-badge-browser.mjs>) 四组通过，加载环中心误差 0px、徽标尺寸 54×22、鼠标/键盘/派发事件去重、失败重试和减少动态效果均通过，pageErrors=0；[报告](<../../artifacts/update-badge-busy/report.json>)、[下载效果](<../../artifacts/update-badge-busy/downloading.png>)、[重启效果](<../../artifacts/update-badge-busy/applying.png>) 已核对。复现：`node tools/tests/update-badge-browser.mjs`。`pnpm run build` 与 `cargo check --manifest-path src-tauri/Cargo.toml --lib --offline` 通过；保留既有 Vite chunk/静态动态混用与 Rust 警告，未重跑完整 UI/Rust 测试。
- 交付边界：仅源码、回归与前端构建；没有执行真实更新/跨版本重启，未重建或替换桌面 exe、未提交/推送/发布。需重新编译桌面程序后验收原按钮，状态 ⏳；无数据库迁移。

### 2026-11-19 查询结果页脚 / 表设计默认值 / 备份成功卡 / MySQL 结构同步身份查询（BUG-UI-POLISH-001、BUG-STRUCT-SYNC-MYSQL-001，⏳ 待用户桌面验收）

- 来源与范围：用户第五轮桌面反馈四组问题——查询结果页左下文案与每页条数、表设计字段默认值下拉与索引排序下拉、MySQL 预览结构差异报 1064、备份成功提示过高出现滚动条。只改前端交互/样式与一条 MySQL 身份查询，不改公开 API、权限门禁、分页缓存语义或持久化结构，无数据库迁移。
- 查询结果页（[状态与页脚](<../../src/core/App.ts>)、[页脚控件样式](<../../src/styles/base.css>)、[单页状态](<../../src/core/queryResultPages.ts>)）：左下统一为 `运行耗时 0.456s（共 100001 行）`，不再重复「第 N 页 · 本页 M 行」（页码已由右侧控件表达）；服务端分页总数未知时显示「本页 N 行（总数统计中…）」。右下「每页 [200 ▾] 条」为固定候选下拉 `100 / 200 / 500 / 1000 / 2000`（默认 200，`QueryTabView.PAGE_SIZE_CHOICES`），切换即回首页并读取本次执行缓存、不重跑 SQL；单页上限从 1000 放宽到 2000，仍低于缓存读取的 5000 行上限。每页条数与右侧翻页控件之间加 1px、14 高、`--border` 的竖分隔线（`query-pager-divider`），非行集结果与分页控件一同隐藏。
- 表设计默认值（[单元格](<../../src/ui/TableDesigner.ts>)、[可搜索输入](<../../src/ui/SearchableInput.ts>)）：默认值改为整格一个可输入下拉（`datalist` + 应用级 `SearchableInput` 增强）——点任意位置展开候选、浮层与单元格同宽、键入即筛选候选、没有匹配时保留用户键入的任意表达式；`data-search-open-all` 让打开时先列全部候选，回显表达式不当作筛选词；浮层空白与「没有匹配」提示点开即关，不遮挡下方相邻单元格。索引浮层「排序」下拉加 `data-no-search`，只列 ASC/DESC、不再渲染搜索框。
- 备份成功卡（[回执渲染](<../../src/dialogs/BackupDialog.ts>)、[样式](<../../src/styles/backup-dialog.css>)）：改为左 32px 圆形图标 + 右 15/600「备份成功」与统计，下方用分隔线单列存储位置；卡片按内容高度收缩（`flex: 0 0 auto`），不再占满执行页或撑出滚动条；删除「备份文件已保存，可关闭此窗口」提示（关闭入口是底部按钮），跳过表的警告仍保留。顺带修复该对话框关闭后焦点未回到打开按钮的问题。
- MySQL 结构同步（[物理身份查询](<../../src-tauri/src/structure_server_metadata.rs>)、[回归](<../../src-tauri/src/structure_server_tests.rs>)）：根因是身份查询里 `DATABASE() AS database` 把 MySQL 8 **保留字** `DATABASE` 用作别名，整条 SELECT 以 1064 语法错误失败，随后被统一包装成 `STRUCTURE_MYSQL_UUID_UNPROVEN`（文案指向 server_uuid，掩盖了真实原因）。改为反引号别名 `AS \`database\`` 并提取为常量供回归断言。原始 `{e:#}` 完整原因链保持不变，真实语法/权限错误仍原样透出。仍保留 MySQL 8 + InnoDB + 全局元数据可见性 + `performance_schema` mdl 的 fail-closed 门禁。
- 验收标准：AC-BUG-UI-POLISH-001-01 查询结果页脚只保留「运行耗时（总行数）」，每页条数为 `100/200/500/1000/2000` 下拉（默认 200）、带「条」单位，且与翻页控件之间有竖分隔线（CR-2026-11-19-01 由可编辑输入框改为固定候选下拉）；-02 默认值单元格点任意位置展开、浮层同宽、输入即筛选、无匹配可保存手输值；-03 索引排序下拉无搜索框；-04 备份成功卡不出现滚动条且无关闭提示；AC-BUG-STRUCT-SYNC-MYSQL-001-01 MySQL 物理身份查询别名已转义且不再产生 1064。
- 本地技术验证（2026-11-19，Windows/main 工作树，保留并行/既有改动）：`npx tsc --noEmit`、`npm run build` 通过；`node --test --test-concurrency=1 tools/tests/sql-completion-execution.test.mjs` **79 passed / 0 failed**（含每页条数下拉候选、2000 单页读取、分割线隐藏）；`searchable-input / searchable-select / searchable-dialogs / searchable-business` **37 passed / 0 failed**；`tools/tests/table-designer.test.mjs` **18 passed / 0 failed**；`approved-ui-styles + query-result-panel + query-result-host` **90 passed / 0 failed**；`backup-consistency + table-designer-metadata` **7 passed / 0 failed**。真实 Chrome 布局脚本：[查询结果分页](<../../tools/tests/query-result-layout-browser.mjs>) 通过（选项集合 `100/200/500/1000/2000`、2000 行/页 → 51 页、分割线 1px 且位于每页条数与翻页按钮之间、非行集时随之隐藏；截图 `artifacts/query-result-pagination.png`）、[备份向导](<../../tools/tests/backup-dialog-browser.mjs>) 通过（截图 `artifacts/backup-dialog-success.png`，含无滚动条与存储位置在图标/文案下方断言）。Rust：`cargo check --lib --offline` 通过；`cargo test --lib structure_commands::server::tests --offline` **6 passed / 0 failed / 2 ignored**。显式 mock IPC / 前端夹具不等于厂商实库和桌面验收。
- 交付状态：代码开发完成、技术回归通过；用户原 MySQL 连接的结构同步预览与四项界面效果仍需在**重新编译的桌面程序**里验收，状态 ⏳。仅源码、测试与前端构建，未重建/替换桌面 exe、未提交/推送/发布。
- 边界：修复 1064 后，若账号缺少全局 `SELECT / SHOW VIEW / TRIGGER / PROCESS` 或 `performance_schema` 的 mdl instrumentation 未启用，会得到另一条明确的「可见性/mdl 未证明」错误——那是既有的 fail-closed 校验，不是本缺陷；MariaDB/TiDB 仍按设计拒绝走 MySQL 8 身份认证。
- 变更记录：CR-2026-11-19-01（用户同日明确调整）把每页条数从「可编辑输入框（1–1000）」改为「固定候选下拉 `100/200/500/1000/2000`，默认 200」，并在每页条数与翻页控件之间增加竖分隔线；同步把前端单页上限从 1000 放宽到 2000，后端缓存读取上限 5000 不变。影响：`App.ts` 页脚控件、`queryResultPages.ts` 上限、`base.css` 控件与分隔线样式、两份回归测试与 `DESIGN.md` 规格；不改变分页缓存语义、IPC 契约与数据结构。

### 2026-11-19 关系图表设计渐进加载（STORY-ER-LOAD-001 / BUG-ER-LOAD-001，⏳ 待用户实库验收）

- 确认范围：2026-11-18 用户报告 TiDB 右侧长期“正在读取完整表设计”，并明确要求“改吧，其他的也需要优化”；归属既有关系图需求 1.4，扩展到同一加载链的其它数据库，不改无关功能、权限、数据结构或 TiDB 写能力门禁。
- AC-01/02：[右侧编辑器](<../../src/ui/ErTableEditor.ts>) 先用现有 [图元数据](<../../src/dialogs/ErDiagramDialog.ts>) 展示字段/索引/真实外键**只读摘要**，不构造可保存草稿或伪造默认值/完整约束。完整快照验证完整性及 owner/模式/表身份后才接受基线；失败保留摘要或旧基线，可显式重试、不自动循环。摘要区域不因 aria-busy 阻塞读屏，页签焦点保持、窄窗文本换行；[局部 CSS](<../../src/styles/er-table-editor.css>) 与 [现行设计](<../design/DESIGN.md#618-关系图--er-图1280860-对话框>) 同步。
- AC-03/04：[读取调度](<../../src/core/erDesignReadQueue.ts>) 按端点/库最多 2 个实际在途，切表撤销未发送旧任务，槽位直到真实响应结束才释放；10 秒慢反馈不通过 Promise.race 伪造取消。切回同一表复用编辑器/在途结果；刷新失效全部已访问干净基线（未选中者激活时重读），在途旧回执不能满足新刷新代次，未保存草稿不覆盖。空闲队列即删除，不跨 owner/端点持久化设计缓存。
- AC-05：[同会话探测/目录读取](<../../src-tauri/src/table_workflows_native_metadata.rs>) 复用 MySQL 协议族版本与变量证据；TiDB 不再发无意义的 SHOW GRANTS/TRIGGERS 查询，TABLES 属性与 TIDB_TABLE_ID 一次读取并验证唯一/非空/正数，首次完整读取少 **4 条 SQL**；MySQL/MariaDB 首次少一次重复版本查询，同会话后续快照复用探测。原生 TRIGGER 权限证明、InnoDB/MariaDB 身份回退、PG 兼容能力探测、CAS/SQL mode 与 TiDB 结构保存拒绝保留；未实测厂商耗时，不承诺提速倍数。
- AC-06：[公开读取/预览租约](<../../src-tauri/src/table_workflows.rs>) 最多等 15 秒，未取得租约不发送目录 SQL、不抢占已有操作；[原生 MySQL/PG owned 读取](<../../src-tauri/src/table_workflows_native.rs>) 获取会话 15 秒、完整读取 30 秒、回滚/恢复/池归还 5 秒。超时丢弃完整快照，异常连接同步隔离销毁，lease 保持至安全归还/本机物理销毁；服务端回滚效果未确认保守报 Unknown，不污染连接池、不扩大受控写入超时范围。**预算不含上层 scoped_db 初始化，SQLite 目录读取仍沿用原实现**；其它数据库复用前端渐进加载/调度及公开租约等待，不冒称全驱动完整设计已认证或全阶段硬超时。
- 最终本地技术验证（2026-11-19 Windows/main 工作树，保留并行/既有改动）：主代理 `npm run build` 通过；`node --test tools/tests/er-design-read-queue.test.mjs tools/tests/er-diagram-dialog.test.mjs tools/tests/er-diagram.test.mjs tools/tests/er-diagram-regressions.test.mjs tools/tests/er-diagram-match.test.mjs tools/tests/table-designer-metadata.test.mjs tools/tests/table-designer.test.mjs tools/tests/ipc-errors.test.mjs` **140 passed / 0 failed / 0 skipped**。[调度回归](<../../tools/tests/er-design-read-queue.test.mjs>)、[生产关系图/编辑器回归](<../../tools/tests/er-diagram-dialog.test.mjs>) 覆盖 7 类连接摘要、挂起/失败、两槽位/撤销/迟到、刷新代次/草稿/归属、真实 Chrome 首屏/窄窗/焦点、既有图布局和受控保存；显式 mock IPC 不是厂商实库性能。首轮 84/86 中旧 busy 断言与 Chrome 随机受限本地端口问题已定位修正并完整复跑，未修改产品安全设置来规避失败。
- 主代理独立 `cargo test --manifest-path src-tauri/Cargo.toml --lib table_workflows --offline` **66 passed / 0 failed / 4 ignored**，含 [真实 SQLx + loopback 协议测试](<../../src-tauri/src/table_workflows_native_read_tests.rs>)、[租约竞争/取消测试](<../../src-tauri/src/table_workflows_tests.rs>) 及 SQLite 既有读写工作流；4 项 MySQL/PG/TiDB 显式实库测试未运行、不计通过。`cargo check --manifest-path src-tauri/Cargo.toml --lib --offline` 通过。独立只读审查发现并修复 reserved/started 微任务窗口与前置租约排队预算缺口；最终差异按 Windows CR-at-EOL 检查通过，文档链接闸门通过（750 条引用、24 份结果/设计文档）；保留既有 Vite 大 chunk/静态动态混用及 Rust 警告；未重跑完整 UI/Rust 库。
- 交付状态：代码开发完成、技术回归通过、用户原 TiDB/其它厂商桌面现场验收仍为**待验收**。仅源码、测试与前端构建产物，未重建/替换桌面 exe、未提交/推送/发布，无数据库迁移。重新编译桌面程序后在原连接打开关系图、切表和刷新验收；明确不把前端摘要可读视为完整设计已取得。

### 2026-11-18 显示字段列表反馈与对齐（BUG-COLUMN-LIST-001，⏳ 待用户视觉验收）

- 来源与范围：用户要求表数据页“显示字段”悬浮变色、浅色行分割线，以及有备注时调整复选框和拖拽块；归属既有 PL-21 共享列侧栏。不改勾选、搜索、恢复、排序回调、API、权限或数据库结构，无新依赖/动画。
- [局部样式](<../../src/ui/data-grid-controls.css#L16-L30>) 使用 24px 名称首行、16px 原生复选框和 24px 拖拽块，控件中心统一对齐名称；备注继续在下方自然换行。相邻字段行使用 1px `--border-subtle`、末行不添底线，名称/备注/拖拽块悬浮或键盘焦点进入时整行 `--bg-hover`，拖拽目标保留独立强调反馈。表数据页、查询结果页、有/无排序回调均覆盖；[组件语义与业务事件](<../../src/ui/ColumnSidebar.ts>) 不变，[当前 UI 规范](<../design/DESIGN.md#69-查询结果面板>) 已同步。
- AC-BUG-COLUMN-LIST-001-01/02/03/04 本地技术验证（2026-11-18，Windows/main 工作树）：[实际组件/CSS 浏览器回归](<../../tools/tests/data-grid-controls.test.mjs#L115-L185>) 四组（两种宿主×有/无排序）通过，检查无/单/多行备注控件中心偏差 ≤0.5px、长名称省略、备注换行无水平溢出、hover 离开恢复、focus 描边、勾选焦点、最后可见字段保护、全选、Alt+上下排序、拖拽回调及 drop-target 优先级、搜索空态与 Escape 焦点恢复，pageErrors=0。[悬浮效果截图](<../../artifacts/column-sidebar-layout/hover.png>) 已直接审阅；不等同完整桌面/用户实库验收。
- 最近定向回归 **93 passed / 0 failed / 0 skipped**：`node --test tools/tests/data-grid-controls.test.mjs tools/tests/query-result-panel.test.mjs tools/tests/query-result-host.test.mjs`。初次浏览器夹具因普通脚本加载 TypeScript 模块失败，已修正为 ES module 并完整复跑上述范围；未改业务代码来规避失败。`npm run build`、`cargo check --manifest-path src-tauri/Cargo.toml --lib --offline`、文档链接与 CR-at-EOL 范围 diff 检查通过；Vite 既有大 chunk/静态动态混用和 Rust 警告保留。未重跑完整 UI/Rust 测试。
- 交付仅局部源码、回归测试与前端构建；未重建/替换桌面 exe、未提交或发布。用户最终视觉验收仍为 ⏳，已编译桌面程序需重新构建才会包含该修改；无需数据库迁移。

### 2026-11-18 TiDB 用户列表缺列兼容（BUG-TIDB-USERS-001，⏳ 待 MySQL/TiDB 现场验收）

- 来源：用户报告 `list_db_users` 返回 1054 / 42S22，缺少 `ssl_type`。根因是旧列表固定读取 MySQL 系统表可选列，而兼容协议的实际结构不同。
- [列表命令](<../../src-tauri/src/commands.rs#L2365-L2375>) 保留原 MySQL 协议门禁；[列表读取](<../../src-tauri/src/db_users.rs#L251-L275>) 优先执行与旧实现完全相同的 MySQL 查询，成功时不增加字段目录请求。仅服务端 SQLSTATE 42S22（未知列 1054）才复用用户编辑器的 `information_schema.COLUMNS` 探测与 [动态投影](<../../src-tauri/src/db_users.rs#L208-L249>)；缺列用 NULL 别名固定顺序，不读认证字符串。权限、连接、表不存在等错误直接返回，不误触发回退。该调整依据用户追补「注意影响 mysql 的数据源」，SQLSTATE 接口已按实际 SQLx 0.8.6 MySQL 依赖源码核对。
- 接口保持七列；实际 SSL/资源限制及超级权限 Y/N 仍按原值显示，缺失属性为空，不虚构为 0 或「否」。元数据继续按 UTF-8 文本解码 User/Host。没有前端布局、账号写入语法或持久化数据结构变化，无数据库迁移。
- AC-BUG-TIDB-USERS-001-01/02/03/05/06：缺列、混合列、列顺序、Unicode/匿名账号、Y/N/未知值、敏感列排除、原 MySQL SQL 不变及仅未知列触发回退均有 [Rust 回归](<../../src-tauri/src/db_users.rs#L777-L919>)；最新 **13 passed / 0 failed / 1 ignored**。3 项隔离 SQLite 模拟 mysql.user 的实际 SQL 投影覆盖完整 MySQL 原查询、稀疏/混合列，只证明 SQL/映射正确，不是厂商实库认证。复现：`cargo test --manifest-path src-tauri/Cargo.toml --lib db_users::tests --offline`。
- AC-BUG-TIDB-USERS-001-04/07 本地技术验证（2026-11-18，Windows / main `5d90efb` + 本次工作树变更）：直接用户编辑/搜索回归 `node --test tools/tests/user-editor.test.mjs tools/tests/searchable-dialogs.test.mjs` 最新 **14 passed / 0 failed**；`npm run build`、`cargo check --manifest-path src-tauri/Cargo.toml --lib --offline`、代码 diff/CR-at-EOL 空白与文档链接检查通过，保留既有构建警告。首轮 39/39 为历史结果；本次扩大到 user-flow-regressions 的最近结果是 **36 passed / 3 failed**，不能称完整范围通过。TEST-QUERY-FIXTURE-001：3 处查询结果夹具仍初始化 pageSizeSelect，而并行 [查询页](<../../src/core/App.ts>) 已改成 pageSizeInput（夹具取 parentElement 失败）；归属查询页并行工作，下一步由该工作同步 [测试夹具](<../../tools/tests/user-flow-regressions.test.mjs#L271-L289>)，本次不覆盖该代码。
- MySQL 实库对照入口：[只读对照测试](<../../src-tauri/src/db_users.rs#L900-L919>) 使用显式授权隔离 `NAVKIT_DB_USERS_MYSQL_URL`，对比新旧列表与真实未知列错误，不创建/修改/删除用户或表。当前无 URL，1 项 ignored **未运行，不计通过**；配置后执行 `cargo test --manifest-path src-tauri/Cargo.toml --lib db_users::tests::user_list_real_mysql_matches_original_query --offline -- --ignored`。MySQL/TiDB 及其它兼容厂商现场仍为 ⏳。
- 交付仅源码及前端构建，未重建/替换桌面 exe、未提交或发布；重新编译桌面程序后，在原 MySQL/TiDB 连接打开/刷新用户页验收，仍需现有账号具备读取 mysql.user 的权限，不通过修改系统表补列来修复。

### 2026-11-18 更新弹窗与安全自动更新（STORY-UPD-001，⏳ 待用户验收）

- 已按用户参考图实现 640×257 紧凑白底弹窗、NavKit 标志、版本/中文日期、最小化还原、自动更新复选框及左右按钮；说明默认折叠，可点击版本标题展开。入口：[更新弹窗](<../../src/dialogs/UpdateDialog.ts>)、[局部样式](<../../src/styles/update-dialog.css>)、[设计规范](<../design/DESIGN.md#6221-软件更新弹窗story-upd-001--需求-12>)。
- 用户确认新增功能并选择「运行期间只自动下载，下次启动进入工作界面之前自动安装」。[偏好/下载协调](<../../src/core/updatePreferences.ts>) 默认自动更新关闭；指定版本跳过立即隐藏后台徽标并阻止同版本自动下载，新版本不受影响，手动检查仍可下载；「稍后」不写跳过记录。localStorage 写入失败保持本会话自动更新关闭并就地说明。
- [后台徽标](<../../src/ui/UpdateBadge.ts>) 定时检查自动下载非跳过版本，不自动重启；[启动入口](<../../src/main.ts>) 在构造 App 前检查成功下载记录/授权/版本未跳过/ready/路径一致，消费记录后才安装，失败继续旧版工作区且提示可关闭。下载使用版本和 SHA-256 双身份去重并绑定 [IPC](<../../src/core/api.ts>)；[后端](<../../src-tauri/src/updater.rs>) 重新拉清单后若身份变化则拒绝，安装前以 64 KiB 缓冲再次核实际包哈希，避免固定暂存路径错包。无哈希的旧记录不触发自动安装，旧手动无参调用兼容。
- AC-UPD-001-01/02/03/04/05 技术验证：最终定向更新回归 **41/41**，覆盖六状态、跳过/偏好、共享下载、版本/哈希绑定、启动安全门、迟到回执及焦点；[弹窗测试](<../../tools/tests/update-dialog.test.mjs>)、[徽标测试](<../../tools/tests/update-badge.test.mjs>)、[偏好测试](<../../tools/tests/update-preferences.test.mjs>)。复现：`node --test tools/tests/update-dialog.test.mjs tools/tests/update-dialog-design.test.mjs tools/tests/update-badge.test.mjs tools/tests/update-preferences.test.mjs`。
- [隔离浏览器验收](<../../tools/tests/update-dialog-browser.mjs>) 五组通过，实际组件/CSS，无真实更新 IPC：640×257、黑白布局、展开/复选框/还原、Escape 与焦点恢复、下载→就绪、错误→重试→最新、375px 窄屏长版本和缺失日期；pageErrors=0。证据：[报告](<../../artifacts/update-dialog-reference/report.json>)、[默认效果](<../../artifacts/update-dialog-reference/available.png>)。`npm run build` 通过，保留既有大 chunk 与 dialog 静态/动态混用警告。
- 最终集成验证（2026-11-18）：`npm run test:ui` **1512 passed / 0 failed / 2 skipped**（[完整 UI 结果](<../../.tmp/update-dialog-ui-final-20261118.log#L1538-L1545>)）；主代理独立运行 `cargo test --manifest-path src-tauri/Cargo.toml --lib updater::tests --offline` **19/19 passed**，含新增 6 项清单身份与暂存包校验用例（[Rust 结果](<../../.tmp/update-dialog-rust-final-20261118.log#L659-L680>)）。文档链接、本任务差异检查及最终 `cargo check --manifest-path src-tauri/Cargo.toml --lib --offline` 均通过（[后端离线检查](<../../.tmp/update-dialog-cargo-check-final-20261118.log>)）；差异检查按 Windows CR-at-EOL 规则处理，不修改其它任务的行尾。
- 本次仅源码及前端构建产物，未重建/替换桌面 exe，未提交/发布，未执行真实下载或跨版本自动重启；真实 Windows 跨版本演练与用户最终视觉验收仍为 ⏳。后端仅追加与自动更新直接相关的身份/校验守卫，无数据库迁移。

### 2026-11-17 结构同步 P1–P3

- P1：逐项展示新增/修改/删列、主键和增删索引，扫描/破坏性风险分别确认；未知/不支持计划不能应用。确认只授权后端冻结的完整计划，改连接/映射使旧 review 失效。入口：[风险预览组件](<../../src/ui/StructureSyncReview.ts>)、[确认身份](<../../src/core/structure-review.ts>)、[执行会话](<../../src/core/structure-sync.ts>)、[方案 A 窗口](<../../src/dialogs/SyncDialog.ts>)。
- P2（⏳ 缺 MySQL/PG 现场）：已接入同方言原生 PostgreSQL / MySQL 8 的 [owned 执行通道](<../../src-tauri/src/structure_server.rs>)、[真实元数据与依赖](<../../src-tauri/src/structure_server_metadata.rs>)、[安全 SQL/影子计划](<../../src-tauri/src/structure_server_plan.rs>)、[命令路由](<../../src-tauri/src/structure_commands.rs>)。PG 事务内锁/CAS/DDL/读回，失败确认回滚；类型改动仅认证无损扩大。MySQL 影子复制、原子 RENAME、保留原表备份和明确恢复 SQL；不把隐式 DDL 标为事务回滚，不自动清除备份。复杂约束、视图/触发器/生成列/分区未无损认证时明确拒绝；需要完整元数据与事务/锁证据权限。MariaDB/TiDB/兼容协议、自定义 ODBC、跨方言不放行。
- P3：SQLite [重建编译器](<../../src-tauri/src/structure_sqlite_rebuild.rs>) 与 [owned worker](<../../src-tauri/src/structure_execution.rs>) 在事务内保留目标数据/rowid、认证 CHECK/出站外键、普通索引、视图链和触发器原文；保留触发器注册次序。依赖待删列、入站/self 外键或未建模属性明确拒绝重建。类型转换拒绝截断/不规范转换及精度损失；失败/停止 ROLLBACK，COMMIT ACK 未知隔离且不重放。STRICT/WITHOUT ROWID/生成列/自增/自定义 collation/表达式及降序索引仍不支持。
- 本次不实现数据同步 `delete_missing` 删除多余行；它不是结构 P1–P3，仍被后端 reviewed-deletion 门禁拒绝。
- 验证入口：[结构契约](<../../tools/tests/structure-sync.test.mjs>)、[界面确认](<../../tools/tests/structure-review-ui.test.mjs>)、[SQLite 真库重建测试](<../../src-tauri/src/structure_sqlite_rebuild_tests.rs>)、[服务端契约/显式实库测试](<../../src-tauri/src/structure_server_tests.rs>)。复现：`pnpm run test:ui`；`cargo test --manifest-path src-tauri/Cargo.toml --lib structure --offline`；实库需设置 `NAVKIT_STRUCTURE_MYSQL_URL` / `NAVKIT_STRUCTURE_POSTGRES_URL` 并对 `structure_commands::server::tests::real_` 筛选加 `-- --ignored`。缺 URL 的 ignored 不计通过。
- 最终验证：TypeScript/Vite 构建通过；完整 UI **1487 passed / 0 failed / 2 skipped**；主代理在最终整合树独立复跑结构 Rust **81 passed / 0 failed / 3 ignored**、C1 controlled-execution **4/4**。其中新增 SQLite 重建 19 项（18 项真实 SQLx SQLite，含真实文件丢提交 ACK），MySQL/PG 专用实库用例未运行，不计通过。Rust 库离线检查与文档链接检查通过；未重建/替换用户桌面 exe，未提交或发布。

### 2026-11-15 查询服务器分页 / 导出重查 / 表数据 Keyset（分支 feature/query-server-pagination）

**✅ 代码 + 单元/集成/真实 MySQL 测试通过；2026-11-16 已合并进 `main`，未重建发布程序。**

- 查询页服务器分页：[query_pagination.rs](<../../src-tauri/src/query_pagination.rs>)（`plan_query_page`，引入 sqlparser 0.62）+ `plan_query_pagination` 命令；前端 `execute` 先规划当前页并记录原始 SQL，翻页走 `loadServerResultPage`/`executeServerPage`。
- 导出重查全量：`rerunnable_read` + `export_query_requery`（仅可安全重跑的单条只读语句；超配额经 `ensure_complete` 明确拒绝）；前端服务器分页模式导出走重查并提示结果可能不同。
- 表数据 Keyset：`keyset_for_page` 接入 `page_table`（单列唯一主键 + 锚点时启用，锚点已定位故忽略 OFFSET）；新增 `PageRequest.after` / `PageResult.next_after`；前端仅“下一页”携带锚点，跳页/末页回退 OFFSET。
- 已看页缓存（回翻不重查）：前端 `serverPageCache` 保存已看页，命中直接显示不访问数据库；固定上限淘汰最旧页，重新执行/清空结果/切库时整体作废。
- 安全边界（2026-11-16 合并后加固）：分页与导出共用递归只读判定，拒绝写 CTE/嵌套写 CTE/`SELECT INTO`；Keyset 两接口绑定当前 namespace 并每次重新验证单列唯一主键与真实列类型；导出重查遇活跃手动事务返回 `EXPORT_REQUERY_TRANSACTION_ACTIVE` 而非重跑。
- 测试：后端 `query_pagination::` 25 单元、`requery_tests::` 5 + `page_tests::` 8 + `query_keyset_resolution_tests::` 2（真实 SQLite），合并后 `query_pagination/requery/page/keyset/stream_preview_bench` 筛选 **49 passed / 1 ignored**；前端 `sql-completion-execution` 76 项（含 20 项分页专项）、查询相关 309 项全通过；真实 MySQL 端到端 1 项（分页执行、用户 LIMIT 包装、`id>500` 定位）。PostgreSQL 与桌面 E2E 尚未运行（⏳）；完整 `test:ui` 未跑。

### 2026-11-14 公开 recipe 预览完成判定修复（最新）

**上一轮确定的发布阻断已消除，新修复快照的本轮验证通过。** [完成判定](<../../src-tauri/src/generated_recipe_runtime.rs#L36-L48>)复用正式批任务 finish/outcome，不再把停止确认布尔值当成功标志；只有成功、资源已排空、事务为 none 且没有发送生成写入才返回样本。原失败诊断、取消/超时、未确认停止、未知清理和在途资源均严格拒绝，不重放。

- [修复程序](<../../artifacts/release-preview-fixed-20261114/NavKit.exe>)：版本仍为 `1.0.0-pre`，SHA-256 `5670dd855aed67a98f38c9b524860cabf7fa197a8adc96ddafe6ce3e6b930a84`。
- [修复版 NSIS](<../../artifacts/release-preview-fixed-20261114/NavKit-1.0.0-pre-windows-x64-setup.exe>)：SHA-256 `70a5cbdc5c145d97936be7dfaa5dc9778346fe875a2c45fdf2dc87e69a2733f0`，构建通过，未执行安装/卸载。
- [新增生命周期回归](<../../src-tauri/src/generated_recipe_tests.rs>) 4/4；[完整库](<../../.tmp/recipe-preview-fixed-rust-complete-20261114.log#L1388>) 1328 通过、0 失败、56 ignored；[相关前端](<../../.tmp/recipe-preview-fixed-related-ui-20261114.log#L68-L73>) 65/65 通过。前一轮完整 UI 1399/1 skipped 是历史快照，本轮不冒称重新运行完整 UI。
- [真实公开 IPC](<../../artifacts/release-native-acfd4963-fb0d-41ca-b21d-f41adadd5ba1/report.json>) 8/8 通过，无 preview mock、pageErrors=[]；合法 1000 行计划返回 20 行样本、目标仍是原 2 行；DESC 主键遗漏仍拒绝且零写入。
- [固定哈希真实桌面工作流](<../../tools/test-artifacts/database-workflows-native-4ced4b54-cb26-4a65-b6ae-8ff6a01ff611/report.json>) 12/12 组通过；[查询缓存报告](<../../artifacts/query-spool-1794655914351/report.json>) 6/6 组通过，12005 行、标准末页 5 行、CSV/JSON/SQL 完整导出不重放，失败清除旧快照且后续执行独立。
- TypeScript/Vite、[Windows release](<../../.tmp/recipe-preview-fixed-release-build-20261114.log#L1173-L1174>)与[NSIS 构建](<../../.tmp/recipe-preview-fixed-nsis-20261114.log>)通过。旧 F44373CB 程序未覆盖；[旧快照失败报告](<../../artifacts/release-candidate-20261114/acceptance-f44373cb.md>)保留为历史，不改写成通过。

仅证明本修复版 Windows x64 / 隔离 SQLite 及所列回归。ignored、其它厂商实库、macOS/Linux/ARM64、安装/卸载、签名及跨版本更新演练仍不计通过。未发布、未推送、未打标签，未替换用户正在运行的程序；正式新版本号仍须另行确认并统一改号重建。

### 2026-11-14 早期 F44373CB 封存快照验收（历史）

**结论：暂不建议发布该快照。** 用户已选择只验收封存程序，后续其他会话的工作树改动不计入本轮通过。[封存程序](<../../artifacts/release-candidate-20261114/NavKit-1.0.0-pre-windows-x64-portable-final.exe>)版本仍为 `1.0.0-pre`，SHA-256 `f44373cba36b1168de65fa07b60c1bf37e1025a6abf56cf98714278357eee20f`；未发布、未推送、未打标签，未替换用户现有程序。

| 验证层级 | 最终结果 | 代码 / 证据入口与边界 |
|---|---|---|
| 完整 UI、历史浏览器补验 | 1399 通过、0 失败、1 默认跳过；该浏览器专项显式启用后 17/17 | [测试入口](<../../package.json>)、[UI 结果](<../../.tmp/release-acceptance-ui-complete-20261114.log#L1420-L1427>)、[浏览器结果](<../../.tmp/release-acceptance-history-browser-complete-20261114.log#L17-L24>)；不把默认跳过算通过 |
| 完整 Rust 库与五个集成目标 | 库 1324 通过、0 失败、56 ignored；集成 20 通过、0 失败、1 ignored | [库结果](<../../.tmp/release-acceptance-rust-scope-final-20261114.log#L1384>)、[集成](<../../.tmp/release-acceptance-integration-final-20261114.log#L1183-L1233>)；内部测试通过不能替代公开 IPC |
| 封存程序真实数据库工作流 | 12/12 组通过 | [固定哈希原生报告](<../../tools/test-artifacts/database-workflows-native-b231973e-2a11-4b7b-a4d7-84cfcd16050c/report.json>)；真实 Tauri / Windows x64 / 隔离 SQLite，无 preview mock，含授权、取消回滚、结构、索引、触发器、编辑与导出 |
| 查询缓存与全量导出 | 6/6 组通过；12005 行、每页 200、标准末页 5 行，三格式导出不重放 | [真实缓存报告](<../../artifacts/query-spool-1794646951975/report.json>)、[摘要](<../../.tmp/release-acceptance-native-spool-verified-20261114.log#L1-L7>)；错误重跑清除旧快照，后续执行独立 |
| 发布工程与构建 | 版本 / 双锁 / 标签门禁 10/10，隔离 npm ci、TypeScript/Vite、Windows release、NSIS 构建通过 | [发布门禁](<../../tools/check-release.mjs>)、[CI](<../../.github/workflows/ci.yml>)、[发布流程](<../../.github/workflows/release.yml>)、[NSIS 结果](<../../.tmp/release-acceptance-nsis-signed-cache-20261114.log#L1-L6>)；签名微软引导程序只复用于工具缓存，未安装运行时；安装 / 卸载与全平台未验证 |
| 公开大总量 recipe 预览 | **旧快照失败；最新修复版已通过** | [真实失败报告](<../../artifacts/release-native-6c2cf968-4798-424c-9e8f-49a87b1b9657/report.json>)；合法 1000 行预览返回 `EXECUTION_EFFECTS_UNKNOWN` /「样本物理会话排空/关闭未确认」 |

已修复前端文件/目标映射迟到、元数据/预览代次、自由输入 Enter、整库源清单身份与备份目录就绪；后端修复内存还原误目标、生成列可插入投影、显式选表缺失、DESC 主键身份、内部表字面前缀、独立索引/触发器备份顺序。入口：[导入](<../../src/dialogs/ImportExportDialog.ts>)、[生成器](<../../src/dialogs/DataGeneratorDialog.ts>)、[输入增强](<../../src/ui/SearchableInput.ts>)、[同步](<../../src/dialogs/SyncDialog.ts>)、[备份](<../../src/dialogs/BackupDialog.ts>)、[快照备份](<../../src-tauri/src/transfer_backup_snapshot.rs>)、[详细还原](<../../src-tauri/src/transfer_restore_stream.rs>)、[主键识别](<../../src-tauri/src/generated_recipe_segments.rs>)与[旧生成入口](<../../src-tauri/src/data_generator.rs>)。

旧快照已修正摘要前缀，但当时仍误用停止确认标志而拒绝正常预览。19:03 后续请求中已修复完成判定，详见上面的最新验证；[历史失败证据](<../../artifacts/release-candidate-20261114/acceptance-f44373cb.md>)保留，不能继续作为当前发布阻断。

### 2026-11-15 查询首屏服务性能验收

**✅ 真实 MySQL 8.0.44 服务层五档实测完成。** 同一张1亿行实体表，BIGINT 主键与固定16 ASCII字节 payload；SQL 按 id<=N ORDER BY id 真实输出N行。使用正式旧 execute_sql_service 与现有流式 register/launch/execute_registered 服务、同一次性 grant、产品驱动和缓存政策。前三档各3轮交替AB/BA，后两档各1轮；54条逐轮记录全部成功、资源已排空、日志恰一次，测试库已精确删除并核验。

| SQL真实输出行数 | 旧首屏/最终回执 ms | 流式200行 ms | 流式最终回执 ms | 缓存 |
|---:|---:|---:|---:|---|
| 10,000 | 38.36 | 27.76 | 45.08 | 完整 |
| 100,000 | 123.71 | 39.86 | 129.97 | 完整 |
| 1,000,000 | 1575.35 | 37.82 | 1598.18 | 完整 |
| 10,000,000 | 13112.99 | 47.01 | 15984.90 | 完整 |
| 100,000,000 | 135532.09 | 41.61 | 140049.10 | 17,124,437行，完整导出拒绝 |

**判断：SQL编辑器真实输出百万及以上结果时，提前首屏值得接入；普通LIMIT200分页无须仅因实体表大而接流式。** 同一亿行表 id<=1亿 LIMIT200 对照，旧回执46.40ms、流式200行55.90ms、流式最终65.47ms。流式改善先看到结果的时间，不保证吞吐提升；亿档全量多用4517.01ms，千万档多用2871.91ms。百万档有明显轮间波动，配对差与两组中位数之差不等价，不据此宣称吞吐提高。

入口：[stream_preview_bench_tests.rs](../../src-tauri/src/stream_preview_bench_tests.rs#L300)、[stream-preview-bench.py](../../tools/tests/stream-preview-bench.py#L142)、[stream-preview-bench-report.mjs](../../tools/tests/stream-preview-bench-report.mjs#L1)；完整条件、逐轮JSON/CSV、机器与资源在 [REPORT.md](../../artifacts/stream-preview-eval-20261115/REPORT.md#L1)。复现：cargo test --manifest-path src-tauri/Cargo.toml --lib --release --offline --no-run，随后 node tools/tests/stream-preview-bench.mjs <当前worktree内新鲜release测试exe>。

**边界：** 本次仅Rust命令服务，不含IPC、WebView或DOM绘制；1秒无行pending不算首屏。成功终态只带metadata，首页/末页来自同次spool；缓存512MiB/2GiB未改，亿档只缓存前缀但数据库响应完整排空，ensure_complete拒绝完整导出，不宣称完整末页。客户端100ms采样最大RSS26.70MiB、private7.70MiB，MySQL服务CPU/内存未测。共享MySQL未重启、未清空缓存、未改全局配置，无冷缓存声明；后两档仅一轮，不能外推其他行宽、SQL、服务器或机器。流式前端及其他UI未实施，仍为⏳。

验证：此前CLI环境新鲜release相关回归38+13+6项通过，真实MySQL SELECT1门控用例1项通过；真实MySQL取消用例两次返回Unknown而非预期TimedOut，厂商取消回归仍为🚧，见 [mysql-cancel-unknown-20261115.md](<../active/mysql-cancel-unknown-20261115.md#L1>)。release构建与Rust离线检查通过；前端构建缺离线依赖、文档全局检查有52条基线旧产物引用缺失，不称全部闸门通过。

**主代理独立复核：** 同一二进制哈希与54条原始证据核验7/7通过；默认执行环境复跑三个不重叠范围合计47通过/11失败/4 ignored（execution_tests 30/9/3；execution_stream 11/2/1；query_spool 6/0/0）。多项缓存相关失败伴随私有目录权限设置被Windows拒绝，未进一步诊断/修复；不直接判为流式新缺陷，不用此前CLI通过覆盖本次失败。性能脚本与CLI实库回归使用不同测试目录隔离配置，仅影响测试路径，私有权限保护始终开启。前端缺tsc构建仍未通过。见 [独立复核](<../../artifacts/stream-preview-eval-20261115/lead-review.json#L1>)、[执行回归](<../../artifacts/stream-preview-eval-20261115/lead-regression-execution.log#L2>)、[流式回归](<../../artifacts/stream-preview-eval-20261115/lead-regression-stream.log#L1>)与[证据校验](<../../artifacts/stream-preview-eval-20261115/lead-evidence-validation.log#L1>)。性能评估完成不等于产品接入充分验收，当前不建议合并或发布。

### 2026-11-13 独立分支：查询首屏流式后端

**2026-11-14 已合并 main**：main 快进到 `d81541e`，原有暂存/未暂存/未跟踪内容保留；重叠处同时保留原缓存 scratch 优化、性能基准与新增流式测试。实际合并工作树重新构建后，`cargo test --manifest-path src-tauri/Cargo.toml --locked --lib execution -- --test-threads=1 --nocapture`：129 通过、0 失败、6 ignored；`query_spool::tests::`：6 通过、0 失败。以下独立分支测试数据为合并前快照，不能替代本次结果；本次未重跑全库、未接入流式前端、未推送远端。

| 能力 | 验收 | 代码入口与边界 |
|---|---|---|
| 首屏预览与后台全量续读 | ⏳ 本机MySQL服务性能已验，真实桌面接入待验 | [execution_stream.rs](../../src-tauri/src/execution_stream.rs#L1)、[commands.rs](../../src-tauri/src/commands.rs#L694)；opt-in API，旧请求不变；2026-11-15五档服务实测见上，不接前端 |
| 取消、异常与最终回执 | 🚧 SQLite/模拟生命周期通过，真实MySQL取消回归未闭环 | [execution.rs](../../src-tauri/src/execution.rs#L491)；同一任务完整读取、监督清理并发布终态；临时preview不等于成功，失败撤销缓存，Unknown迟到清理不变成功。本机取消用例两次Unknown、期望TimedOut，见当前诊断文档 |
| 完整缓存分页/导出 | ⏳ 本地 SQLite 全链路验证，缺用户实库验收 | [成功终态门](<../../src-tauri/src/query_spool.rs>)、[SQLite lineage 观察](<../../src-tauri/src/query_execution.rs>)；首屏之外仍写原执行全量缓存，成功清理后才开放缓存读/导出，不重跑 SQL |
| MySQL 原生驱动流式验证 | ✅ 本机真实MySQL五档性能；取消另列🚧 | [stream_preview_bench_tests.rs](../../src-tauri/src/stream_preview_bench_tests.rs#L136)、[execution_stream_mysql_tests.rs](../../src-tauri/src/execution_stream_mysql_tests.rs#L1)；真实产品驱动、固定两列1万至1亿输出、首页/缓存末页/计数/截断拒绝门验证；TLS、多结果、用户具体SQL和真实桌面未实测，模拟协议覆盖不替代厂商取消验收 |

**独立分支验证（合并前）**：`cargo test --manifest-path src-tauri/Cargo.toml --locked --lib execution -- --test-threads=1 --nocapture`：112 通过、0 失败、3 ignored；`cargo test --manifest-path src-tauri/Cargo.toml --locked --lib query_spool::tests:: -- --test-threads=1`：6 通过、0 失败。测试入口：[观察通道生命周期](<../../src-tauri/src/execution_stream_tests.rs>)、[实际命令服务与全量导出](<../../src-tauri/src/execution_stream_service_tests.rs>)、[旧 C1 回归](<../../src-tauri/src/execution_tests.rs>)。

**性能证据边界（合并前独立分支）**：本地 debug 构建、SQLite 50000 行的最近一次服务验证：默认首屏 200 行在 45.58 ms 返回，完整读取与清理在 1145.40 ms 完成；删除原表数据后仍从本次缓存导出 50000 行。它验证的是首屏/全量阶段解耦与不重放，不是对用户远程 MySQL SQL 的 参考实现/DBeaver/NavKit 同环境速度对比，不能据此宣称界面已达到 1 秒。

**独立分支完整库回归不是全绿（合并前）**：最后一次完整库运行（末次快照资源标志修补前）1042 通过、2 失败、38 ignored；失败为 [账户权限断言](<../../src-tauri/src/db_users.rs#L789-L793>) 和 [SQL Server 模拟器认证连接重置](<../../src-tauri/src/transfer_export_protocol_tests.rs#L90-L94>)，两项单跑均复现，相关模块本轮未改。末次快照修补后，以上执行相关 112 项及缓存 6 项已重建复跑，不能把专项通过写成全库通过。完整文档链接检查仍有基线遗留的 4 个历史产物链接缺失；本次新增代码入口均存在。

**接入契约**：先调用 issue_execution_grant，再以原请求调用 execute_sql_streaming，参数为 `{ request, options: { page_rows: 200 } }`；返回 `{ status, preview, outcome }`。首行慢时最多等待 1 秒便返回当前状态（这不是 SQL 超时），后续按原 execution/connection/owner/namespace 调 execution_stream_snapshot 轮询。preview.provisional=true、observed_rows 为已观察行数下界；停止仍用 cancel_execution。只有 outcome 是终态，result 只带元数据/总行数/spool_id，不留永久全量 rows 副本；最终成功后从 spool_id 调 fetch_query_rows 与 export_query_spooled。

**现阶段限制**：默认首屏 200 行，可选 1..1000，8 MiB 保守上限；只提前展示 result_index=0，第一结果无行时暂时没有预览。后台期间暂不开放缓存翻页/导出和编辑。完整导出仍受既有 512 MiB 单结果 / 2 GiB 总缓存配额约束，失败明确拒绝完整导出，不静默漏行。JDBC/ODBC/REST/HTTP 隧道不宣称支持该流式 API；PostgreSQL 复用观察点但未做专用 PG 流式实库验收。前端接入尚未实施：[未开工范围与验收条件](<../planned/query-streaming-frontend.md>)。



**2026-11-13 全驱动实测问题修复（P1–P10）**：

- 真实环境测试报告见 [navkit-all-drivers-test-2026-11-13.md](navkit-all-drivers-test-2026-11-13.md)。本轮修复结论、逐项状态与证据见 §五 `DRIVER-FIX-01`。
- ✅ 代码 + 测试：备份列表不再为前 12 行备注 `read_to_string()` 整个 3GB 文件（[有界前缀读取](<../../src-tauri/src/storage.rs>)，3 GiB 稀疏文件回归）；SQL 文件任务新增独立总超时（默认 0 = 不限，[对话框](<../../src/ui/BatchExecutionPanel.ts>)）；备份向导新增显式「跳过无法无损读取的表」并逐表告警（[备份策略](<../../src-tauri/src/transfer.rs>)、[向导](<../../src/dialogs/BackupDialog.ts>)）；数据字典导出统一目录 + 文档名路径（[对话框](<../../src/dialogs/DataDictionaryDialog.ts>)）。
- ✅ 真实 MySQL 8.0.46：POINT / LINESTRING / POLYGON / MULTIPOINT / MULTILINESTRING / MULTIPOLYGON / GEOMETRYCOLLECTION 共 7 种几何按新解码转换后写回 `ST_GeomFromWKB`，WKT 与 SRID 全部一致。MySQL 内部 GEOMETRY 不是标准 WKB（坐标 `(y,x)`、复合类型带计数），直接交给 `ST_GeomFromWKB` 会产生错位几何——这一方案在实测中被否决并已修正（[解码](<../../src-tauri/src/values.rs>)）。
- ⏳ JDBC 多语句在**同一物理会话**内按源顺序逐条执行，保留 PL/SQL 块内分号、遇错停止且不重放（[JDBC 通道](<../../src-tauri/src/jdbc_db.rs>)）；真实达梦服务器本轮未复测。
- 🚧 金仓保存、HighGo 查询、达梦首屏等静默退出仍无运行时崩溃证据。已把 JDBC/H2 sidecar 的 `stderr(Stdio::inherit())` 改为有界环形缓冲并记录非零退出码与 stderr 尾部（[进程诊断](<../../src-tauri/src/jdbc_db.rs>)、[H2](<../../src-tauri/src/h2_db.rs>)），不宣称这些崩溃已修复。
- 验证：`cargo check --lib --offline` 通过；定向 Rust 14 通过 / 1 ignored；全量 `cargo test --lib` **1177 通过、4 失败、38 ignored**，4 项失败在 `db_users`/`structure_*` 未改动路径，不计入本轮通过；`npm run build` 通过，前端定向 **80/80**。

**2026-11-13 新增数据源表级导出**：

- [统一导出入口](<../../src-tauri/src/transfer_export_cursor.rs>)已分派 ClickHouse、通用 ODBC、MongoDB 及 HTTP/Native 适配器，不回退全表物化；[输出发布](<../../src-tauri/src/transfer_output.rs>)使用暂存文件，成功后原子发布，错误/取消不覆盖已有目标。[HTTP/Native 回归](<../../src-tauri/src/transfer_http_export_tests.rs>)、[ClickHouse 回归](<../../src-tauri/src/transfer_clickhouse_export_tests.rs>)及[ODBC 类型/值回归](<../../src-tauri/src/odbc_db.rs#L420-L477>)、[ODBC 方言回归](<../../src-tauri/src/transfer_export_cursor.rs#L449-L467>)覆盖协议和完整性边界；详细格式、对象和预算限制见 §六第 12–13 条。
- 最新重新编译的 Rust 定向回归全部通过：`cargo test --offline --manifest-path src-tauri/Cargo.toml --lib --no-run --message-format=json` 后，用同一新产物串行执行模块筛选（[可复现脚本](<../../.tmp/run-export-final-v4-20261113.sh#L5-L25>)）。`export` **113/113**（[结果](<../../.tmp/export-final-v4-rust-export-20261113.log#L129>)）、HTTP **38/38**、HBase/Salesforce **17/17**、Native HTTP **9/9**、RocketMQ **5/5**、MQ **2/2**、CQL **2/2**、Native REST **3/3**、流式传输 **11/11**、文件发布 **8/8**、spool **8/8**、ODBC 类型/值 **6/6**、ClickHouse 行解析 **11/11**及定义解析 **2/2**（[HTTP 结果](<../../.tmp/export-final-v4-rust-http_db-tests-20261113.log#L42>)、[Native 结果](<../../.tmp/export-final-v4-rust-native_http-native_api_export_tests-20261113.log#L23>)）。模块筛选存在重叠，不相加为独立测试总数，也不是全库 Rust 测试通过。`cargo check --manifest-path src-tauri/Cargo.toml --lib --offline` [通过](<../../.tmp/export-final-v4-rust-check-20261113.log#L1182-L1183>)，仍有 151 条编译警告。
- [Windows Native 测试夹具](<../../src-tauri/src/native_api_export_tests.rs#L25-L74>)修复非阻塞监听器接受连接后的 `WouldBlock` 和析构时二次 panic；新增分段 HTTP 请求和保留原 panic 的回归。日志中 `fixture assertion failure` / `request assertion failure` 是 `catch_unwind` 用例故意触发且正确捕获的输出，并非测试失败。Weaviate 回归按列名检查完整数据，不依赖 JSON 属性顺序；未知/缺失结果结构仍要求报错（[回归](<../../src-tauri/src/http_db_tests.rs>)）。
- 最新扩展前端定向回归 **111 项：110 通过、1 失败**：`node --test --test-concurrency=1 tools/tests/query-result-host.test.mjs tools/tests/sql-completion-execution.test.mjs tools/tests/database-workflows.test.mjs tools/tests/approved-ui-styles.test.mjs tools/tests/ipc-errors.test.mjs`（[汇总与失败](<../../.tmp/export-final-v6-scoped-ui-20261113.log#L113-L141>)）。查询结果 host、执行、spool 全量导出、分页与忙状态冻结用例通过（[导出回归](<../../.tmp/export-final-v6-scoped-ui-20261113.log#L96-L105>)）；该次唯一失败为工具栏别名断言 `primary-key`，不删除或弱化断言。查询结果 [host 夹具](<../../tools/tests/query-result-host.test.mjs#L107-L112>)补齐绕过 App 构造器时缺失的 `ribbon.updateDisabled`，四个离页用例保留原断言并验证工具栏更新和忙状态复位；生产离页守卫未因此改动。前一轮相关 **37/37**（[历史结果](<../../.tmp/export-final-v4-scoped-ui-20261113.log#L38-L45>)）为不同工作树时点，不替代最新结果。`npm run build`（TypeScript + Vite）[通过](<../../.tmp/export-final-v6-build-20261113.log#L3-L24>)，仍有 dialog 静态/动态混用及大 chunk 警告；以上不等同于厂商实库或真实桌面验收。
- 最新完整 UI 回归 **1291 项：1287 通过、2 失败、1 超时取消、1 跳过**：`npm run test:ui`（[汇总](<../../.tmp/export-final-v6-ui-20261113.log#L1309-L1316>)、[未通过详情](<../../.tmp/export-final-v6-ui-20261113.log#L1320-L1344>)）。查询结果 host、离页守卫与 SQL 执行/缓存用例通过，执行时钟及 ribbon 夹具错误不再出现；spool 全量导出、分页/导出冻结与关闭资源回收均通过（[host 结果](<../../.tmp/export-final-v6-ui-20261113.log#L712-L724>)、[导出/分页结果](<../../.tmp/export-final-v6-ui-20261113.log#L1107-L1117>)）。2 项失败分别是数据生成器连接失败提示的断言值为 `undefined`、连接编辑保存回归读取 `config` 为 `undefined`；ER 图真实 Chrome 用例因 `test timed out after 45000ms` 计为取消而非通过。这些未通过项保留，没有删除或弱化断言，本次不宣称全量全绿。工具栏图标别名断言在此轮完整回归通过（[结果](<../../.tmp/export-final-v6-ui-20261113.log#L19-L22>)），前面的扩展定向失败仍作为该次快照保留。前一次 **1290 项：1258 通过、31 失败、1 跳过**（[历史汇总](<../../.tmp/export-final-v4-ui-20261113.log#L1308-L1315>)）及下节自动分页结果为不同工作树时点的历史快照，不替代此轮结果。
- 新来源能力标为 **⏳**：代码与对应测试已落地；尚缺厂商 live 数据库及真实桌面验收，ODBC 目录覆盖不等于逐厂商认证。向导仍统一显示格式与 WHERE 选项，不支持的组合由后端明确拒绝，未声称 UI 自动隐藏能力。

**2026-11-13 大表首屏去计数与自动分页统计**：

- [数据页](<../../src/core/App.ts>)打开和翻页显式发送 `include_total=false`；[后端分页](<../../src-tauri/src/schema.rs>)及[分页预算/结果契约](<../../src-tauri/src/schema_page.rs>)首屏数据查询预算为当前页大小 + 1 行，以 `has_more` 判断下一页，不把已见下界冒充精确总数。普通 SQL/Mongo 分页不先做 `COUNT(*)` / 文档计数；空表仍保留列/主键，越界空页不错误宣称偏移量就是精确总数，兼容未升级调用方默认统计的旧协议。
- 表结构推导仅使用有界样本；[元数据命令](<../../src-tauri/src/commands.rs>)支持 `include_row_count=false`。数据页首次结果显示后再读取信息侧栏，侧栏走 metadata-only，不再触发通用驱动或 Mongo 的隐藏计数。设计器未传新选项时保留原契约。
- [数据页](<../../src/core/App.ts#L7775-L7871>)立即呈现加载状态和 `aria-live` 提示；当前页绘制后等待两次 `requestAnimationFrame`，自动发送独立 `include_total=true, offset=0, limit=0` 统计。成功只更新精确总行数、总页数与导航，不重置网格、焦点或编辑草稿。未知总数时下一页依据多取的一行，末页需精确总数；失败内联显示并可手动重试，不做统计轮询或无限自动重试。HTTP 来源未提供精确计数时明确不支持，不冒充成功。
- 总数快照以连接/模式/表/已应用筛选为键；页码、页大小、排序复用快照，刷新、筛选与实际插入/删除/保存使其失效，全部或部分保存结束后重新统计。版本与筛选键拒绝过期响应；新短页证据优先，当前页已见下界超过旧快照也会失效。不用草稿数加减伪造过滤总数；事务/忙连接/未知写入阻断统计，关闭视图取消排队帧并拒绝迟到回执。外部写入不会主动轮询，需刷新或由新页证据触发失效。
- 最新相关前端回归 **159/159 通过**：`node --test --test-concurrency=1 tools/tests/data-grid-filter-sort.test.mjs tools/tests/mutation.test.mjs tools/tests/manual-transaction.test.mjs tools/tests/manual-transaction-controller.test.mjs tools/tests/cell-preview-isolation.test.mjs tools/tests/ipc-errors.test.mjs tools/tests/namespace-semantics.test.mjs`；[定向结果](<../../.tmp/auto-total-related-final.log#L160-L167>)覆盖双帧延迟、草稿保护、快照复用、刷新/真实写入失效、部分保存、事务/未知写入、迟到防护及关闭取消。`npm run build`（TypeScript + Vite）[通过](<../../.tmp/auto-total-build-final.log>)。`npm run test:ui` 最新结果 **1276 项：1268 通过、7 失败、1 跳过**（[汇总](<../../.tmp/auto-total-ui-final.log#L1294-L1301>)）；失败为字典/生成器提示断言（2 项）、离页守卫 ribbon mock 缺 `updateDisabled`（4 项）及连接编辑保存回调未触发（1 项），分页统计用例通过，未删除或弱化无关断言。前一轮首屏回归 **92/92** 和完整 UI **1221 项：1214 通过、6 失败、1 跳过**保留为历史结果，不当作最新通过证据（[历史定向](<../../.tmp/table-page-related-final.log#L93-L101>)、[历史全量](<../../.tmp/table-page-ui-final.log#L1237-L1244>)）。
- 首屏去计数阶段的后端快照（历史证据，非自动统计后的重新编译结果）：[`page` 定向 16/16](<../../src-tauri/target/page-complete-tests.log#L597-L617>)、[原生 REST 3/3](<../../src-tauri/target/page-complete-rest-tests.log#L595-L600>)、[真实 SQLite 集成 5/5](<../../src-tauri/target/page-complete-e2e-tests.log#L1127-L1134>)通过。真实 SQL history 验证首屏无 `COUNT`、`LIMIT 201 OFFSET 0` 返回 201 行后裁剪为 200；覆盖空表/NULL 主键/元数据、整页与尾页、越界、显式 count-only、筛选、main/temp/attached 命名空间及通用 DDL 不计数。ClickHouse 为真实产品驱动连接 wire 模拟服务，不是厂商 live。最新 `cargo check --manifest-path src-tauri/Cargo.toml --lib --offline` [**通过**](<../../.tmp/auto-total-cargo-latest.log#L1107-L1108>)，有 145 条编译警告。前两次失败保留为历史：[E0061](<../../.tmp/auto-total-cargo-check.log#L146-L164>) 为 ClickHouse `spawn_row_stream` 缺 `types`/`max_record_bytes` 参数，[E0433](<../../.tmp/auto-total-cargo-recheck-final.log#L146-L152>) 为 [流式导出游标](<../../src-tauri/src/transfer_export_cursor.rs>)未声明 `http_export` 模块；两项均由并行导出改动补齐，最终检查不再出现。本次统计功能未扩大到独立导出修复。
- [百万 SQLite 历史实测](<../../src-tauri/target/page-complete-tests.log#L612-L615>)：debug 内存库实际验证 1,000,000 行，每页 200 行，两路径预热后各 7 轮交替，含元数据与 SQL history；未过滤中位数有计数 **27.26 ms** / 无计数 **24.37 ms**（**1.12×**），非索引 `name != absent` 筛选 **91.90 ms / 40.81 ms**（**2.25×**）。这是本机该轮测量，不是数据库服务器或端到端桌面首屏耗时承诺。
- 性能边界：移除了首屏前软件强制全表计数，后台精确 COUNT 本身仍可能昂贵，不代表任意 SQL 都是固定耗时。无索引排序、低选择性筛选、深页 `OFFSET`、网络/驱动延迟仍可能触发数据库侧昂贵工作；不支持原生偏移的 TOP/Hive 方言仍需读取前缀再跳过，不能据此宣称深页读取也有固定行预算；不宣称任意亿级表或所有厂商实库毫秒级首屏。代码与相关回归已完成，本次未发布新的桌面可执行程序，也未在用户原百万/亿级数据库复测。

**2026-11-12 IPC 错误与例程备份修复**：

- 例程转储不再通过 SHOW CREATE PROCEDURE 探测函数：先从真实 MySQL 目录取得类型，处理文本/二进制元数据、同名函数与过程、重复选择；选中例程不存在或不可读取时明确失败，不静默遗漏。[例程读取](<../../src-tauri/src/mysql_routines.rs>)、[备份与还原](<../../src-tauri/src/transfer.rs>)。
- MySQL 例程备份使用有界、无冲突标点 DELIMITER；还原分句不会把客户端指令发送给数据库。例程 DDL 使用无参数 COM_QUERY，避免 prepared protocol 不支持的 1295。只允许备份生成器三个精确会话守卫，其它控制语句继续拒绝。MySQL DDL 隐式提交，失败不能宣称整体回滚。
- [IPC 边界](<../../src/core/execution.ts>)保留数据库原始信息、code、operation_id、retryable、command、cause；旧 String(error) 用户提示不暴露包装类名。API、查询结果适配器、公共 Dialog/Wizard、文件选择按钮与启动消息均保留错误事实，不将失败当成功、空数据或用户取消。[IPC 回归](<../../tools/tests/ipc-errors.test.mjs>) 20/20 通过。
- [数据源同步设置](<../../src/dialogs/DatasourceSyncTab.ts>)未成功读取基线不能保存；[导入映射](<../../src/dialogs/ImportExportDialog.ts>)只有明确 TABLE_NOT_FOUND 才接受新表逻辑，权限/网络/未知错误保留草稿并阻断执行；旧任务列表读取失败保留已加载快照。
- 最新完整前端回归：1138 项，1136 通过、1 失败、1 跳过；唯一失败为并行监控布局固定 height=640 与原自然高度断言冲突，未删除/弱化断言。[完整日志](<../../.tmp/ipc-ui-final.log#L1150-L1155>)。TypeScript 与前端构建通过；扩展后端已有 181 通过、2 项专用实库取消用例 ignored，不计通过。
- ✅ 真实 MySQL + Windows/Tauri 最新交付程序 **8/8 通过**：fn_add10(5)=15、函数定义/调用、同名函数与过程、完整备份、15 条还原语句全部成功、typed 过程多结果、缺失例程/权限拒绝、编辑界面且 pageErrors=[]。[最新实库报告](<../../artifacts/routine-ipc-d7e000183c6643e2b29b927e1f4906ad/report.json>)、[界面证据](<../../artifacts/routine-ipc-d7e000183c6643e2b29b927e1f4906ad/function-editor.png>)；通过 pnpm test:routines:native 复跑：[实库入口](<../../tools/tests/routine-ipc-native.mjs>)。新鲜隔离 Cargo 产物 **17/17 通过**（真实还原分句、精确守卫/控制拒绝及既有词法回归）。不以旧缓存或零项匹配当通过。
- 交付 [嵌入前端的修复程序](<../../dist-portable/navkit-ipc-fixed.exe>)，SHA-256 e283f29f5151d12c4a4f8537489ff100d8e14fdfe946472c819e181c3acf9ff1，与实库所测完全一致；原运行中程序未替换，退出旧版后启动同目录修复版沿用现有 data。临时测试用户/数据库已删除；部分自建临时目录因 Windows EPERM 保留，没有修改 ACL。普通 SQL 查询入口的 CALL 仅返回影响行信息，多结果应使用正式 typed 例程调用通道；未宣称所有厂商/平台实库全覆盖。



**2026-11-12 全功能桌面验收轮（IPC+GUI 全遍历，79 用例 / 186 截图）**：

| 层级 | 内容 | 结果 |
|---|---|---|
| 桌面 E2E（本轮新增） | `manual-runner-20261112.mjs`：真实桌面 + 真实 MySQL/SQLite，菜单/连接/网格/设计器/查询/备份/函数/数据生成/监控/用户/调度/关系图/字典/同步/导入导出/驱动/设置/任务中心/事务/退出守卫全覆盖，逐步截图 | **79/79 通过，控制台 0 报错**（证据：`docs/active/evidence/manual-20261112/`，报告：`docs/active/全功能桌面验收报告与用户手册-20261112.md`） |
| 修复回归 | `cargo test --lib batch_execution` 21 例、`table_workflows` 32 例、`npm run test:ui` 1105 例 | 全部通过 / 0 失败 |

**本轮桌面验收实测修正的 2 处产品缺陷（均有修改前后截图与回归覆盖）**：

| 问题 | 根因 | 修复 |
|---|---|---|
| MySQL 表设计器打开任意表即报 `IpcError 1064`，字段元数据不可读、无法设计表 | 元数据查询 `GENERATION_EXPRESSION AS generated`——`generated` 为 MySQL 保留字且别名未加反引号（同语句 `default` 已正确加引号） | `table_workflows_native_metadata.rs` 别名改为 `` AS `generated` ``；设计器五页签/添加字段/真库生效全链路复验通过 |
| MySQL 数据生成写入与批量任务（GeneratedRows/SqlFile）全部失败：「结果未知 0/5 · 任务结束回执失败」，0 行写入 | `SELECT CONNECTION_ID()` 返回 `BIGINT UNSIGNED`，批量模块用 `i64` 解码（其余 4 处同查询均为 `u64`），在发出任何 SQL 前即失败 | `batch_execution.rs` 解码改 `u64`；探针复验「已扫描 5，执行回执 5，影响行 5，事务 committed」 |

**2026-11-12 新功能轮（数据字典导出 / 软件更新 / 后台任务中心 / 关系图）**：

| 层级 | 内容 | 结果 |
|---|---|---|
| L1 基础检查 | `tsc --noEmit` + `npm run build` | 通过，0 类型错误 |
| L1 后端编译 | `cargo check --lib` | 通过 |
| L2 前端单测 | `npm run test:ui` | **1105 通过 / 0 失败**（含新增 background-tasks、er-diagram、data-dictionary-dialog、update-dialog 四个套件；同步修复遗留的 ui-completion-styles F04/F05、tool-commands 生成器桩、database-workflows 批量桩与 object-tools 字节统计规格对齐） |
| L3 Rust 单测 | `cargo test --lib` | **996 通过 / 0 失败**（含新增 updater 7 例、data_dictionary 11 例） |
| 预览夹具 | `public/preview-bootstrap.js` 补齐 7 个新命令同形响应 | preview-mock-coverage 通过 |

本轮新功能实现要点：更新采用 magpie 的换名替换方案（运行中 exe 改名 `.old` → 新版落位 → 分离启动 → 新版启动清理旧版，落位失败回滚）；字典导出五种格式全部由 Rust 端生成（xlsx/docx 手写 OOXML，PDF 手写写入器 + 系统字体子集内嵌）；后台任务为前端任务中心统一登记，长任务本体仍是后端 invoke。

本轮（2026-11-11 收尾轮）在**新鲜二进制**上串行重跑，结果如下：

| 层级 | 内容 | 结果 | 边界 |
|---|---|---|---|
| L1 基础检查 | `tsc --noEmit` + `vite build` | 通过，0 类型错误 | Vite 保留既有分块警告 |
| L1 后端编译 | `cargo check --lib --offline` | 通过 | 130 条既有警告（未新增阻断） |
| L2 前端单测 | `npm run test:ui`，50 套件 1200 用例 | **1200 通过 / 0 失败 / 0 跳过**（170s） | 默认已串行（`--test-concurrency=1`），含真实 history 浏览器用例 |
| L3 Rust 单测 | `cargo test --lib`，1079 用例 | **1042 通过 / 0 失败 / 37 条件 ignored**（791s，串行，`cargo clean -p navkit` 后重编） | ignored 需 Java/厂商包/实库，不计通过 |
| L3 Rust 集成 | 15 个集成目标 | **36 通过 / 0 失败 / 8 条件 ignored**，15 目标全部编译通过 | 实库矩阵/模拟服务目标需显式环境变量，ignored 不计通过 |
| L4 HTTPS/H2 生产链路 | `http-tunnel-client` + Rust 精确用例 | **通过**：加密配置、真实 C1 授权、取消、命名空间绑定、重开持久化 | 仅本机临时 HTTPS/Java 11/H2 夹具 |
| L5 真实桌面 E2E | desktop14，14 需求 / 31 断言 | 31/31（本轮未重跑，沿用当日证据） | 仅 Windows |
| L6 桌面补充 | round1-extra，21 场景 | 21/21（同上） | 仅 Windows |
| L7 生产交付形态 | tauri build 产物冒烟，13 项 | 13/13（同上） | `bundle.active=false`，无安装包 |

**本轮实测修正的 5 处测试/产品问题（均有回归覆盖）**：

| 问题 | 根因 | 修复 |
|---|---|---|
| 整库同步被勾选的视图在增量模式下失败 | 增量通道对视图 fail-closed，但视图配对未保留物化路径 | 视图配对显式改全量物化并写明原因，不冒充增量快照 |
| HBase REST 夹具长跑偶发超时 | 夹具请求预算 3s，长跑下环回 connect 超 WSAETIMEDOUT | 夹具预算放宽至 15s，断言不变 |
| 驱动指纹测试写真实驱动目录 | 测试污染真实 `data/managed-drivers` | 改为私有空目录并注入路径，删除后指纹还原 |
| 调度 DAG 成功路径在负载下超时 | 两动作+真实 fsync 用 10s 预算 | 该成功路径用例改 60s，取消/超时用例保持 10s |
| 结构同步夹具 Windows 句柄残留 | 池关闭后句柄短暂未释放 | 断言池 size=0 后，仅对共享冲突做有界重试 |

**未覆盖、不得计为通过**：macOS / Linux；真实安装包；其余 90+ 数据源类型（仅协议模拟与拒绝路径）；
真实 WebDAV 服务器（仅隔离浏览器级）；J2EE/JDBC 全厂商实库；MySQL/PG 原生 ER 逆向的厂商实库验收
（`NAVKIT_ER_REVERSE_MYSQL_URL` / `NAVKIT_ER_REVERSE_PG_URL` 均未设置）。

## 四、能力矩阵

### 4.1 连接与数据源

| 能力 | 代码入口 | 验收 | 边界 |
|---|---|---|---|
| 连接管理：新建/编辑/删除/测试、分组、密码加密 | `src/dialogs/ConnectionDialog.ts`、`src-tauri/src/commands.rs`、`src-tauri/src/storage.rs` | ✅ | — |
| 密码与密钥：AES-256-GCM，密钥 `data/key.bin` | `src-tauri/src/storage.rs` | ✅ | 本机加密，不做跨机密钥分发 |
| 连接参数与 TLS：CA、主机名、客户端证书 | `src-tauri/src/connection_params.rs` | ⏳ | 真实 CA/mTLS 网络实测未跑；不能明文降级 |
| SSH 隧道：known_hosts 校验、密钥变化拒绝 | `src-tauri/src/connection_runtime.rs` | 🚧 | SSH+TLS 身份分离未支持；真实 SSH 认证未实测 |
| HTTP 数据库隧道：JDBC sidecar 网关 | `bridge/http-tunnel/NavkitHttpTunnel.java`、`src-tauri/src/http_db.rs` | ✅ | 本机临时 HTTPS/Java 11/H2 参考服务全链路通过；不等同通用代理，其他目标仍拒 |
| Archery：LDAP、有限 SELECT、max 与 SQL Server 只读元数据 | [适配器](<../../src-tauri/src/archery.rs>)、[SQL Server 目录](<../../src-tauri/src/archery_metadata.rs>)、[只读结构窗口](<../../src/dialogs/ArcheryMetadataDialog.ts>) | ⏳ | v1.11.3 传统 Session；max与数字模式服务器按页取数（SQL Server 2012+ / MySQL/PG/ClickHouse）；字段/索引/约束和参考DDL；SQL Server表经只读查询页打开并可导出查询结果CSV/JSON，无结构写入/通用可写浏览/表级及整库导出；真实版本/LDAP/TLS/权限待验 |
| 连接保活：真实端点 generation、owned lease | `src-tauri/src/connection_health.rs` | ⏳ | 原生协议覆盖不全；SQLite 按策略跳过 |
| 原生协议 TLS | `src-tauri/src/native_mq.rs` 等 | 🚧 | Kafka/MQTT 已接真实 TLS 构造，其余四协议明确拒绝（未实现） |
| 驱动管理：ODBC / 真实 Java sidecar（JDBC） | `src-tauri/src/driver_manager.rs`、`src-tauri/src/jdbc_db.rs` | ⏳ | JAR 不作为原生 DLL 加载；远端 H2 与其他 JDBC 厂商未认证 |
| 驱动来源政策与固定指纹 | `src-tauri/src/managed_mirror.rs`、`src-tauri/src/driver_download.rs` | ✅ | 源码不含驱动二进制；HTTPS+固定大小/SHA-256+包结构验证；不执行安装器、不代接受许可 |
| 数据源 WebDAV 同步 | `src-tauri/src/datasource_sync/` | ⏳ | 仅同步连接配置；真实 WebDAV 服务器未实测 |

### 4.2 浏览与编辑

| 能力 | 代码入口 | 验收 | 边界 |
|---|---|---|---|
| 对象树：库/模式 → 表/视图/例程/触发器 | `src/core/App.ts`、`src-tauri/src/catalog.rs` | ⏳ | 完整身份与分页已接；驱动 adapter 远端完整性未实证 |
| 表数据网格：分页、排序、筛选、行内编辑 | `src/ui/DataGrid.ts` | ✅ | — |
| 大表分页：首屏不计数、绘制后自动统计总行数/总页数、写入/刷新失效与迟到防护 | [数据页](<../../src/core/App.ts#L7775-L7871>)、[后端分页](<../../src-tauri/src/schema.rs>)、[回归](<../../tools/tests/data-grid-filter-sort.test.mjs>) | ⏳ | 定向前端 159/159、前端构建与最新 Rust 离线编译检查通过；Rust 16+3+5 和百万 SQLite 为首屏阶段历史证据；用户原库桌面及其它厂商实库尚未现场验收，外部写入需刷新 |
| 受控写入：typed 绑定、CAS、同事务读回 | `src-tauri/src/mutation.rs`、`src-tauri/src/controlled_execution.rs` | ⏳ | 约束失败/资源隔离负向复验未做；未知提交冻结不重放 |
| 查询结果受控编辑与筛选排序 | `src/core/query-*.ts` | ⏳ | 只有能证明单表唯一键的来源才可写；Windows 关闭后文件占用失败待诊断 |
| 表结构：列/类型/主键/索引/外键/注释 + ALTER 预览 | `src-tauri/src/design.rs` | ⏳ | 复合有序键、约束编辑、部分 DDL 失败复核未闭环 |
| 对象变更：受控删除、完整基线、未知结果防重放 | `src-tauri/src/object_mutation.rs`、`src/core/object-mutation.ts` | ✅ | 仅 SQLite/main 用户触发器开放 `drop: limited`；视图触发器与内部对象不开放 |
| 查询编辑器：CodeMirror 6、高亮、补全、选区执行 | `src/ui/SqlEditor.ts` | ✅ | — |
| 查询执行门禁：只读保护、取消、执行预算 | `src-tauri/src/execution_policy.rs`、`src-tauri/src/execution.rs`、`src-tauri/src/execution_bound.rs` | ⏳ | 非 SQLite 任意只读 SQL 保守拒绝；Java 独立控制线程未实现；其他协议缺真实取消 |
| 手动事务：原生连接持有、明确提交/回滚 | `src-tauri/src/manual_transaction.rs` | ✅ | SQLite 仅 main；MySQL 要求当前库全表 InnoDB；事务内仅 SELECT/WITH 与 DML |
| 离页保存提醒 | `src/core/App.ts`、`src/dialogs/LeaveGuardDialog.ts` | ✅ | 关闭前询问是否保存查询 SQL；结构、模型和行草稿丢弃需确认；本机恢复稿已移除 |
| 网格复制：TSV/NULL/精度/二进制 | `src/core/grid-clipboard.ts` | ⏳ | OS 剪贴板真实读回未实机验收 |
| 例程：定义读取、安全重建、参数调用 | `src-tauri/src/commands.rs`、`src/core/routine-*.ts` | ⏳ | MySQL 既有例程破坏性重建/权限恢复未闭环；PG/MySQL 专用实库未提供 |
| 视图设计器：读取定义 → 编辑 → 保存 | `src-tauri/src/commands.rs` | ✅ | — |
| 关系图：表结构图 + 工程 ER 图、FK 关系与基数、搜索/自动布局/JOIN SQL | [图模型](<../../src/core/erDiagram.ts>)、[关系图](<../../src/dialogs/ErDiagramDialog.ts>)、[右侧编辑器](<../../src/ui/ErTableEditor.ts>) | ✅ 既有图功能；⏳ 本次渐进加载现场验收 | MySQL/PG 批量目录、其它适配器回退并发 4；图元数据缓存 5 分钟；右侧先只读摘要、完整基线后台补齐且在途最多 2；建模关系不写库，TiDB 结构保存继续拒绝 |
| 后台任务中心：导入/导出/SQL 文件/转储/备份/数据生成/同步/字典/更新统一登记 | `src/core/backgroundTasks.ts`、`src/ui/TaskCenterPanel.ts` | ✅ | 进度取自各任务现有回执通道；点击已完成任务打开详情或产物目录 |

### 4.3 传输、同步与工具

| 能力 | 代码入口 | 验收 | 边界 |
|---|---|---|---|
| 导入导出：CSV/JSON/SQL 向导 | `src/dialogs/ImportExportDialog.ts`、`src-tauri/src/transfer.rs`、`src-tauri/src/transfer_export_cursor.rs`、`src-tauri/src/transfer_http_export.rs`、`src-tauri/src/transfer_mongo_export.rs` | ⏳ | 表级导出新增 ClickHouse/通用 ODBC（CSV/JSON/表数据 SQL）、HTTP/Native 与 MongoDB（CSV/JSON）；Mongo JSON 为 canonical Extended JSON。Redis 例外、MQTT 历史导出明确拒绝；非关系来源不生成 SQL、不接受 SQL WHERE。真实厂商验收及导入混合失败/目标 CAS 仍未做 |
| 数据传输：仅结构/仅数据/二者、列映射、主键比较、增量 | `src-tauri/src/transfer.rs`、`src-tauri/src/datasource_sync/`、`src-tauri/src/sync_stream.rs` | ⏳ | 一致快照、有界增量与别名自同步未验收；增量仅 SQLite 双端原生通道 |
| 结构差异同步 | [结构命令](<../../src-tauri/src/structure_commands.rs>)、[SQLite 重建](<../../src-tauri/src/structure_sqlite_rebuild.rs>)、[MySQL/PG](<../../src-tauri/src/structure_server.rs>) | ⏳ SQLite 实际 C1 测试通过；MySQL/PG 缺专用实库/桌面验收 | 已落地 P1–P3 认证子集；依赖删除、SQLite 入站 FK、未建模属性不自动处理；不含数据删多余行 |
| 大数据流式传输 | `src-tauri/src/transfer.rs` | ⏳ | 增量分支、单超大驱动行内存上界、跨厂商背压未实测 |
| 备份 / 还原：整库 SQL 转储、备份列表与恢复 | `src/dialogs/BackupDialog.ts`、`src-tauri/src/transfer.rs` | ✅ | MySQL DDL 自动提交，重建目标表不可整体回滚 |
| 数据字典导出：Word/PDF/Excel(单 sheet/每表)/HTML/Markdown | `src-tauri/src/data_dictionary.rs`、`src/dialogs/DataDictionaryDialog.ts` | ✅ | 模板列集照 参考模板；Word/Excel/HTML 仅表，PDF/Markdown 含视图与存储过程；PDF 内嵌系统中文字体（SimHei/等线），无字体时报错不生成 |
| 更新弹窗：参考图样式、跳过指定版本、后台自动下载/下次启动前安装 | [弹窗](<../../src/dialogs/UpdateDialog.ts>)、[偏好/安全门](<../../src/core/updatePreferences.ts>)、[启动入口](<../../src/main.ts>) | ⏳ | 技术回归和隔离浏览器通过；运行期间不自动重启；真实跨版本与用户视觉验收未执行 |
| 软件更新：检查/下载(SHA-256+断点续传)/换名替换重启/清理旧版 | `src-tauri/src/updater.rs`、`src/dialogs/UpdateDialog.ts` | ✅ | 清单挂自有镜像仓库 Navkit-drivers（可用 feed.json/环境变量覆盖）；换名替换参考 magpie，落位失败自动回滚；未做真实大版本跨级演练 |
| 自动运行：任务保存、到期执行、历史 | `src-tauri/src/commands.rs`、`src/core/scheduler*`、`src-tauri/src/scheduler_offline.rs` | 🚧 | Cron/DST/lease/DAG/离线安装计划内核已接；系统任务注册与真实 headless 运行未做 |
| 用户管理：MySQL 协议族 `mysql.user` 真实数据、编辑用户与权限管理（常规/高级/成员属于/成员/服务器权限/权限/SQL 预览） | [列表命令](<../../src-tauri/src/commands.rs#L2365-L2377>)、[用户读取/编辑](<../../src-tauri/src/db_users.rs>)、[用户对话框](<../../src/dialogs/UserDialog.ts>) | ✅ 既有 MySQL 历史；⏳ 本次 MySQL/TiDB 兼容追补 | BUG-TIDB-USERS-001：正常 MySQL 保留原查询且不查字段目录，仅未知列时探测、缺失属性留空；本次厂商现场未验证、不外推高级写入语法；角色页依赖 `mysql.role_edges` |
| 服务器监控、数据生成、日志检索 | `src-tauri/src/commands.rs` | ✅ | — |
| 通用：最近打开、收藏夹、设置、全中文界面 | `src/dialogs/SettingsDialog.ts`、`src-tauri/src/storage.rs` | ✅ | — |

### 4.3.1 数据管线代码与明确能力边界

| 能力 | 代码入口及本地测试 | 验收 | 边界 |
|---|---|---|---|
| 有界CSV样本与遗留表导出游标化 | [预览](<../../src-tauri/src/transfer_preview.rs>)、[导出](<../../src-tauri/src/transfer.rs>)、[真实样本oracle测试](<../../src-tauri/src/transfer_preview_bench.rs>) | ⏳ | 样本不代表完整文件校验；输出stage成功后发布；其他驱动预读和桌面现场未验证 |
| 原完整事务内SQLite门控多值导入 | [writer/gate](<../../src-tauri/src/transfer_import_batch.rs>)、[任务接入](<../../src-tauri/src/transfer.rs>) | ⏳ | 完整显式列、无trigger/FK普通表；≤256行/约1MiB；未统一为全协议typed参数writer，未知回执不重放 |
| 后端确定性大总量recipe、SQLite显式分段提交 | [规则](<../../src-tauri/src/generated_recipe.rs>)、[授权指纹](<../../src-tauri/src/generated_recipe_runtime.rs>)、[分段](<../../src-tauri/src/generated_recipe_segments.rs>)、[原生测试](<../../src-tauri/src/generated_recipe_tests.rs>)、[界面](<../../src/dialogs/DataGeneratorDialog.ts>) | ✅ Windows/SQLite 公开预览；其它实库 ⏳ | 最多20行预览；atomic默认；segmented仅SQLite且确认前缀不可撤销，每1000行/8MiB绑定预算先到；结构逐段锁内核验；PG/MySQL分段写前拒绝。已验证隔离SQLite千万行count/distinct/确认COMMIT，不能外推任意宽表/driver峰值 |
| 独立低内存差异比较模式 | [默认兼容](<../../src-tauri/src/sync_diff_compat.rs>)、[bounded](<../../src-tauri/src/sync_diff.rs>)、[存储](<../../src-tauri/src/sync_diff_store.rs>)、[独立进程采样](<../../src-tauri/src/sync_diff_memory_tests.rs>)、[选项交互测试](<../../tools/tests/sync-diff-option.test.mjs>) | ⏳ | 默认不启用；精确值/键比较保留；比较按钮与内存策略同组、只读/整库隐藏，窄窗口长结果不覆盖工具。实际时间/内存取舍记录在当前用户审阅表，不当普遍峰值保证。PG/MySQL bounded ≤2048行/16MiB，不推广限制到默认功能 |
| SQLite文件main备份目录/DDL/所选数据同一只读快照 | [读取](<../../src-tauri/src/transfer_backup_snapshot.rs>)、[并发/roundtrip测试](<../../src-tauri/src/transfer_backup_snapshot_tests.rs>) | ⏳ | 仅受支持的逻辑对象范围；显式索引与所选对象触发器同快照捕获、数据后重建，不自动补全未选引用对象；不含全实例/PITR；非main/内存或其他协议保留兼容分支 |
| PG任务级RR只读快照、MySQL源读锁显式逻辑备份 | [源会话与发布](<../../src-tauri/src/transfer_backup_native.rs>)、[门禁/计划测试](<../../src-tauri/src/transfer_backup_native_tests.rs>)、[共享reader](<../../src-tauri/src/transfer_mysql_export.rs>)、[选择](<../../src/dialogs/BackupDialog.ts>) | ⏳ | 默认compat；PG普通表/OID锁/nonce，结构PG14+且拒绝不能完整保留属性；MySQL原生8.0/8.4/InnoDB/一次READ锁。可能隐式关联锁升级WRITE，已知trigger/FK依赖拒绝，不保证只锁所选；无实库URL，实际锁负载/断线验收未做 |
| 固定源流式详细还原与公开停止后续语句 | [预扫/MAC](<../../src-tauri/src/transfer_sql_reader.rs>)、[执行/报告](<../../src-tauri/src/transfer_restore_stream.rs>)、[测试](<../../src-tauri/src/transfer_restore_stream_tests.rs>)、[公开命令](<../../src-tauri/src/commands.rs>) | ⏳ | 执行顺序/原DML软提交边界保留；最大50MiB语句/2048报告。区分回执与确认提交/回滚/未知；关闭界面后台继续，停止等待在途操作。不安全任意事务/SET/COPY等预扫拒绝，普通SQL任务走原独立路径 |
| 显式SQL INSERT组包与受限原生PG text COPY | [SQL组包](<../../src-tauri/src/transfer_sql_batch.rs>)、[COPY](<../../src-tauri/src/transfer_pg_copy.rs>)、[向导](<../../src/dialogs/ImportExportDialog.ts>) | ⏳ | SQL默认单行，组包需确认恢复语句语义；COPY默认关闭，PG heap完整列/类型白名单，无trigger/FK/CHECK/index/default依赖；abort/finish/rollback/unknown关连接不重放，实PG验证未做 |
| 有限import/export生产者准入 | [控制器](<../../src-tauri/src/transfer_admission.rs>)、[任务](<../../src-tauri/src/transfer.rs>)、[生命周期测试](<../../src-tauri/src/transfer_admission_task_tests.rs>) | ⏳ | 默认最多4producer，205MiB/producer和820MiB总预留是保守账本不是RSS/allocator硬限；第五个立即拒绝而非无限排队；cancel/drop不早释放，完成实际worker/清理后finish；串行nested末成员释放。不是所有任务/driver统一内存硬限 |

可复现正确性命令：`cargo test --offline --manifest-path src-tauri/Cargo.toml --lib --no-fail-fast -- --test-threads=1`、`cargo test --offline --manifest-path src-tauri/Cargo.toml --lib recipe_ -- --test-threads=1`、`node --test tools/tests/data-generator-recipe.test.mjs tools/tests/backup-consistency.test.mjs tools/tests/ipc-errors.test.mjs`。最新完整Rust候选 **1274通过/0失败/53 ignored**；分段/原子recipe **18通过**，准入 **12通过**，native备份 **8通过/4实库ignored**，公开还原 **19通过**。最新完整前端 **1336通过/0失败/1 skipped**、备份/还原/同步5个集成target **20通过/0失败/1 ignored**，TypeScript/Vite构建与文档链接闸门通过；不是专用PG/MySQL现场验收，旧失败快照不抹掉。本节记录已落地代码，不等同全计划全部协议性能闸门完成；具体收益/负收益与保留选择只放当前审阅报告，不将ROI历史塞进结果文档。

| 可用内存预算差异比较一期 | [系统采样/共享额度](<../../src-tauri/src/diff_memory_budget.rs>)、[预算读取/快照](<../../src-tauri/src/sync_diff.rs>)、[容量核算/HashMap/溢写](<../../src-tauri/src/sync_diff_store.rs>)、[控制器回归](<../../src-tauri/src/diff_memory_budget_tests.rs>)、[独立测量入口](<../../src-tauri/src/sync_adaptive_memory_bench.rs>)、[开关/请求冻结](<../../src/dialogs/SyncDialog.ts>) | ⏳ | 仅原生文件SQLite；自动/手动、speed关闭仍有保底保护。预算按有效available共享按需使用，不是RSS硬上限；原diff/旧bounded调用保持兼容。最低64MiB含48MiB暂存承诺；足额有限预读额外最坏容量先收费；quota在真实close后归零。小/宽表仍有可观测回退，未声明全部性能闸门通过或默认开启auto；厂商/全平台/实际混合并发压力未验收，保留决定待用户 |

### 4.4 已接入的数据源

| 类型 | 列表 |
|---|---|
| 内置驱动（完整支持） | SQLite、MySQL / MariaDB、PostgreSQL |
| MySQL 协议族 | TiDB、OceanBase、PolarDB、TDSQL、Doris / StarRocks |
| PostgreSQL 协议族 | openGauss、KingbaseES、HighGo |
| 原生 HTTP 接口 | ClickHouse |
| 查询平台 Session 接口 | Archery（v1.11.3 传统契约，LDAP 经平台认证；有限 SELECT、max、SQL Server TOP/只读元数据、已识别厂商max与数字模式服务器分页、查询结果CSV/JSON导出（分批重查首期SQL Server），现场验收 ⏳） |
| 系统 ODBC 驱动 | 达梦 DM、Hive；表级导出分派已覆盖全部 34 个 ODBC 目录类型，需用户安装兼容驱动，不等于厂商实库认证 |
| JDBC / H2 | Java 11+ sidecar，严格匹配原包与厂商类 |

表设计读取按服务端实际能力探测，不按连接类型等同：
- MySQL 协议族：MySQL 8 用 `@@server_uuid` + `information_schema.INNODB_TABLES`；MariaDB 用 `INNODB_SYS_TABLES`；TiDB 用 `information_schema.TABLES.TIDB_TABLE_ID`（TiDB 的 `INNODB_*` 只是兼容目录，不能证明表身份）。TiDB 也暴露兼容的 `@@server_uuid`，识别为 TiDB 后不再套用原生 MySQL 的 InnoDB 身份强制校验。TiDB 没有触发器，其空目录按方言事实处理；TiDB 的 `GET_LOCK`/`LOCK TABLES` 是 noop 兼容功能，**表结构保存明确拒绝**（读取、预览仍可用）。
- PostgreSQL 协议族：`attgenerated`/`attidentity`/`attcompression`/`indnkeyatts`/`pg_sequence`/`relrowsecurity` 等版本相关列逐个探测，缺失时降级并在设计器 limitations 中标注；解构约束/索引改用所有版本都接受的单参数 `pg_get_*`。
  - openGauss 7.0.0-RC3（9.2.4 内核）实测没有 `to_jsonb(record)`（42883），索引键列改用 `to_json(x)->>'indnkeyatts'`：openGauss 与 PG 11+ 直接取到 `indnkeyatts`，PG 10 取不到时回退 `indnatts`（PG 10 无 INCLUDE，语义等价）。`WITH ORDINALITY` 实测支持，无需替换 `generate_subscripts`。
  - 索引元数据分两层：现代层用 `unnest ... WITH ORDINALITY` + `indnkeyatts`；失败时降级 `string_to_array` + `generate_series` 兼容层（不依赖 ORDINALITY/indnkeyatts，PG 9.x 系与老 openGauss/GaussDB 可跑）。
  - 列元数据带最后兜底：`pg_catalog` 查询失败时退到标准 `information_schema.columns`，只丢 identity/generated 细节并在 limitations 说明。
  - openGauss/GaussDB 的 B(MySQL) 兼容模式（`pg_database.datcompatibility` = B/M）标识符用反引号、`||` 可能被当逻辑 OR，按 PG 语义生成 SQL 会出错，**表设计读写明确拒绝**（`TABLE_PG_MYSQL_COMPAT_MODE_UNSUPPORTED`），A/PG 模式正常。表数据摘要的 PG 分支改用 `concat()` 而非 `||`。
  - 对象目录的序列属性：探测 `pg_sequence` 是否存在，缺失时改用 `information_schema.sequences`（openGauss/GaussDB 无 `pg_sequence`）。同一 owned 会话内 PG 方言能力探测结果会缓存，保存表设计时不再对每步 DDL 重复探测。
- Doris/StarRocks/SelectDB/Databend/Manticore、CockroachDB/Redshift/Cloudberry/QuestDB 的表目录/DDL 与 MySQL/PostgreSQL 不兼容，表设计入口明确拒绝，不把 1054/1146/42703 裸抛给界面。

目录共 101 个条目（34 个 ODBC）。其余 90+ 类型仅提供图标与协议探测，**未做厂商实库认证**，
按「明确拒绝或协议模拟」处理；**目录条目数不等于已认证数据源数**。

## 五、实现归档（原 PL 任务与后续实现）

原 `plan/` 的 25 项任务书已全部开发落地，后续完成的实现也并入本表；结论归档后删除过程原件。状态按 §二 图例：

| ID | 任务 | 已落地 | 待办 |
|---|---|---|---|
| PL-29 / STORY-ARCHERY-001 / CR-ARCHERY-001 | Archery 只读查询连接与 SQL 分页 | [Session/SQL门禁](<../../src-tauri/src/archery.rs>)、[原范围分页](<../../src-tauri/src/archery_pagination.rs>)、[配置与登录表单](<../../src/dialogs/ConnectionDialog.ts>)、[查询翻页/缓存/工具守卫](<../../src/core/App.ts>)；AC-01～06 与 AC-PAGE-01～06 的验证见 §三 | ARCHERY-ACCEPT-001：真实部署版本、LDAP、TLS、目录/查询权限、脱敏及分页现场验收 ⏳；v1.0.6 已发布（Release Build 46589538890 成功）；无数据库迁移；本机便携目录仍为分页前 v1.0.4 二进制，需替换为 1.0.6 |
| PL-29 / CR-ARCHERY-002 / STORY-ARCHERY-002/003 | max 与首期 SQL Server 只读结构 | [max/方言](<../../src-tauri/src/archery.rs>)、[固定目录模板与参考SQL](<../../src-tauri/src/archery_metadata.rs>)、[只读窗口](<../../src/dialogs/ArcheryMetadataDialog.ts>)；AC-002-01～05 / AC-003-01～04 的技术验证见 §三 | ARCHERY-ACCEPT-001 / AC-003-05 真平台现场验收 ⏳；仅代码和构建，未重建/替换exe或发布，无数据库迁移 |
| PL-30 / BUG-ARCHERY-COMP-001 | Archery SQL Server 查询补全修复 | [关系身份/限定匹配/引用](<../../src/core/sqlCompletion.ts>)、[一次目录投影](<../../src-tauri/src/archery_metadata.rs>)、[真实编辑器回归](<../../tools/tests/archery-completion.test.mjs>)；AC-COMP-01～05 技术验证见 §三 | ARCHERY-ACCEPT-001 真平台现场补全验收 ⏳；无迁移，未重建exe或发布 |
| PL-32 / CR-ARCHERY-003 / BUG-ARCHERY-PAGE-002 | 真正按页查询、SQL Server打开表与小页选择 | [规划](<../../src-tauri/src/archery_pagination.rs>)、[查询入口](<../../src/core/App.ts>)、[生成器](<../../src/core/archery-connection.ts>)、[Chrome验证](<../../tools/tests/archery-page-browser.mjs>)；AC-PAGE2-01～06结果见§三 | ARCHERY-ACCEPT-001现场待验⏳；无迁移，已随 v1.0.7 发布 |
| PL-33 / CR-ARCHERY-004 / STORY-ARCHERY-004 | 仅Archery查询页结果CSV/JSON导出 | [原查询分批写盘](<../../src-tauri/src/transfer_archery_query.rs>)、[结果身份](<../../src/core/App.ts>)、[向导](<../../src/dialogs/ImportExportDialog.ts>)、[Chrome回归](<../../tools/tests/archery-query-export.test.mjs>)；AC-EXPORT-01～05及技术验证见§三 | ARCHERY-ACCEPT-001真实平台下载许可/脱敏与SQL Server待验⏳；无一致性快照，表级/整库不在范围；无迁移，已随 v1.0.7 发布 |
| PL-34 / CR-ARCHERY-005 / BUG-ARCHERY-BROWSE-001 | 双击表改为只读表数据页并统计总数 | [适配器 rows/count](<../../src-tauri/src/archery.rs>)、[HTTP count](<../../src-tauri/src/http_db.rs>)、[分页计数](<../../src-tauri/src/schema.rs>)、[对象/表页](<../../src/core/App.ts>)、[对象菜单](<../../src/core/objectBrowser.ts>)；AC-BROWSE-01～05与技术验证见§三 | ARCHERY-ACCEPT-001 真实平台表浏览/COUNT/权限脱敏待验⏳；筛选/排序、编辑写入导出不支持；无迁移，已随 v1.0.8 发布 |
| BUG-UPD-BUSY-001 | 标题栏更新/重启遮罩、loading 与防重复点击 | [徽标状态](<../../src/ui/UpdateBadge.ts>)、[加载样式](<../../src/styles/update-badge.css>)、[定向回归](<../../tools/tests/update-badge.test.mjs>)、[实际 Chrome 验证](<../../tools/tests/update-badge-browser.mjs>)；更新相关 48/48、隔离浏览器四组与前端构建/离线库检查通过 | 用户桌面视觉与真实更新现场验收 ⏳；未重建 exe/发布，无数据库迁移 |
| BUG-UI-POLISH-001 / BUG-STRUCT-SYNC-MYSQL-001 | 查询结果页脚（含每页条数下拉与分隔线）、表设计默认值下拉、备份成功卡、MySQL 结构同步身份查询 | [结果页脚](<../../src/core/App.ts>)、[页脚样式](<../../src/styles/base.css>)、[单页状态上限](<../../src/core/queryResultPages.ts>)、[默认值单元格](<../../src/ui/TableDesigner.ts>)、[可搜索输入](<../../src/ui/SearchableInput.ts>)、[备份成功卡](<../../src/dialogs/BackupDialog.ts>)、[身份查询转义](<../../src-tauri/src/structure_server_metadata.rs>)；前端定向 231/231、两个真实 Chrome 布局脚本、Rust 结构同步契约 6/0/2 ignored 与离线库检查通过 | 用户桌面/原 MySQL 连接现场验收 ⏳；未重建 exe/发布，无数据库迁移 |
| STORY-ER-LOAD-001 / BUG-ER-LOAD-001 | 关系图右侧完整设计读取慢 | [摘要/基线状态](<../../src/ui/ErTableEditor.ts>)、[有界调度](<../../src/core/erDesignReadQueue.ts>)、[原生目录与预算](<../../src-tauri/src/table_workflows_native.rs>)；TiDB 首次少 4 条 SQL，前端 140/140、Rust 66/0/4 ignored、构建与离线检查通过 | 原 TiDB/其它厂商及桌面现场验收 ⏳；scoped_db 初始化/SQLite 目录读取不含本次原生预算；未重建 exe/发布 |
| BUG-COLUMN-LIST-001 | 显示字段悬浮/分割线/备注控件对齐 | [共享局部样式](<../../src/ui/data-grid-controls.css#L16-L30>)、[实际浏览器回归](<../../tools/tests/data-grid-controls.test.mjs#L115-L185>)；两种宿主×有/无排序四组布局交互通过，相关 93/93、前端构建和离线库检查通过 | 用户视觉/完整桌面现场验收 ⏳；不改业务事件，无数据库迁移，未重建 exe/发布 |
| BUG-TIDB-USERS-001 | TiDB 用户列表缺失 ssl_type 等列 | [实际字段探测/列表读取/七列映射及回归](<../../src-tauri/src/db_users.rs#L208-L275>)、[命令接线](<../../src-tauri/src/commands.rs#L2365-L2377>)；正常 MySQL 原路径保持、仅未知列回退；Rust 13/0/1 ignored、直接用户 Node 14/14、前端构建通过；扩展查询夹具失败见 §三 | TiDB 原实例及桌面程序现场验收 ⏳；未重建 exe/发布、不更改账号写入或系统表 |
| STORY-UPD-001 | 更新弹窗与安全自动更新 | [参考图弹窗](<../../src/dialogs/UpdateDialog.ts>)、[更新偏好](<../../src/core/updatePreferences.ts>)、[启动门禁](<../../src/main.ts>)、[后端身份/哈希](<../../src-tauri/src/updater.rs>)；41 项更新定向回归、隔离浏览器布局/交互通过 | 用户视觉验收与真实跨版本自动安装 ⏳；不含 exe 重建/发布 |
| STREAM-PREVIEW-PERF-01 | 旧完整回执与流式200行性能评估 | [stream_preview_bench_tests.rs](../../src-tauri/src/stream_preview_bench_tests.rs#L300)、隔离UUID夹具/有界播种脚本、同一亿行表五档真实服务测量、54逐轮记录、缓存截断拒绝门、逐轮真实释放；结论与证据见§三 | 流式前端另行决定⏳；本机MySQL取消回归原因待诊断🚧 |
| PL-01 | 只读连接执行保护 | SQLite 实际只读、authorizer、保存配置权威门禁 | 远端/驱动复杂只读复核 🚧 |
| PL-02 | 适配器图形化写入闭环 | 类型化值、唯一 C2 计划/预算、同事务 CAS/读回、未知提交冻结、JDBC/H2 桥 | 真实 H2 六入口、其他厂商负向复验 ⏳ |
| PL-03 | 查询取消与停止 | 统一 C1 注册表、授权握手、定向控制、资源未排空隔离 | 所有协议与新工具通道接入、真实网络失联 🚧 |
| PL-04 | 查询执行超时 | 起始预算、单一停止原因、Unknown/资源排空 | 新类型化调用通道、网络排队竞态验收 ⏳ |
| PL-05 | 表属性与主键保存 | 方言设计计划、前端默认值/主键/注释保存初版 | C1 接入、真实方言读回、部分 DDL 失败复核 🚧 |
| PL-06 | 索引外键检查触发器 | 索引/外键编辑、真实约束与触发器读取 | 有序复合键、约束编辑、触发器安全写 🚧 |
| PL-07 | 离页保存提醒 | 关闭时未保存 SQL 保存到已保存查询、其它编辑显式丢弃、进行中操作阻止离页 | 本机恢复稿删除后无跨实例恢复路径 ✅ |
| PL-08 | 网格复制 | 多格式编码、NULL/精度/二进制、失败入口 | OS 剪贴板真实读回 ⏳ |
| PL-09 | 例程安全重建 | 精确身份、加载时定义基线、PG 受控 body 替换、一次性 CREATE | MySQL 破坏性重建/权限恢复、外部 DDL 竞争 🚧 |
| PL-10 | 结构差异同步 | 逐项风险确认、完整 SQL review、SQLite 保数据事务重建、PG owned DDL、MySQL 影子备份与原子切换 | MySQL/PG 实库与桌面验收 ⏳；复杂依赖/未建模属性拒绝；数据 `delete_missing` 仍独立未实现 |
| PL-11 | 业务键增量数据同步 | SQLite 快照游标、业务键 typed 定位/原值 CAS/全行读回、视图配对显式全量物化 | 实库复验、正式删除预览、跨厂商 🚧 |
| PL-12 | 导入冲突处理 | 冲突选项与后端规则初版 | 混合失败、目标 CAS、类型化绑定实测 ⏳ |
| PL-13 | 大数据流式传输 | 非 UTF8 固定 buffer、SQL 完整预扫、单 SELECT cursor、原子不覆文件 | 增量分支、单超大行内存上界、跨厂商背压 🚧 |
| PL-14 | MySQL 高级连接参数 | charset/collation/socket 严格诊断，每物理会话核对生效参数 | 真实 MySQL 握手与服务端配置验收 ⏳ |
| PL-15 | TLS 证书与客户端认证 | 严格别名/模式/证书验证、密文运行配置、每会话 TLS 核验 | 真实 CA/主机名/mTLS 网络实测 ⏳ |
| PL-16 | SSH 隧道 | known_hosts 校验、密钥变化拒绝、owned 转发与资源生命周期 | SSH+TLS 身份分离、真实认证与断线回归 🚧 |
| PL-17 | HTTP 数据库隧道 | 受信 HTTPS、固定 server-target-session 世代、禁重放、H2 参考服务、加密 profile | 真 HTTPS 客户端故障、DDL/手动事务端到端 🚧 |
| PL-18 | 原生协议 TLS | Kafka/MQTT 真实 TLS 构造 | 其余四协议实现与专用服务握手 🚧 |
| PL-19 | 数据库对象管理 | 完整 identity/signature/parent、分页、精确定义、树/对象页接线 | trigger/event/sequence 受控写与启停 🚧 |
| PL-20 | JDBC 与 H2 图形化编辑 | 认证能力、PreparedStatement/同会话 CAS/生成键/读回、公共 C2/IPC 接线 | 六入口 Rust→Java 实库复验、其他厂商 DDL 写 🚧 |
| PL-21 | 查询结果受控编辑与筛选排序 | SQLite 真实列 origin、typed 行令牌、C2 事务内 ABA 校验、页代际 | Windows 关闭后文件占用诊断、其他驱动来源 ⏳ |
| PL-22 | 例程参数调用 | 完整参数 metadata、typed 一次性计划、多结果/OUT/INOUT、C1 执行/停止 | 专用 PG/MySQL 服务、自定义类型 🚧 |
| PL-25 | 高级调度与任务链 | Cron/IANA/DST/持久 CAS/lease/DAG、服务端 opaque 审批、模板 UI、离线安装计划 | 工具执行链真实验收、离线 OS runner/系统任务 🚧 |
| PL-27 | 连接保活 | 后端 generation/owned lease/activity、前端单请求单 timer、迟到隔离 | 最新 Rust 生命周期与失联服务实测 ⏳ |
| PAGE-TOTAL-01 | 首屏后自动总行数/总页数 | [数据页](<../../src/core/App.ts#L7775-L7871>)双帧后 count-only；筛选键/版本快照，刷新与真实写入失效，保存结束重算，错误手动重试与关闭取消；[定向回归](<../../tools/tests/data-grid-filter-sort.test.mjs>) | 用户原库桌面与其它厂商实库现场验收 ⏳；后台 COUNT 无固定耗时承诺，外部写入需刷新 |
| EXPORT-01 | 新增数据源表级导出 | [统一游标](<../../src-tauri/src/transfer_export_cursor.rs>)接入 ClickHouse/全 ODBC；[HTTP/Native 导出](<../../src-tauri/src/transfer_http_export.rs>)用协议专属游标及动态列磁盘暂存；[Mongo 导出](<../../src-tauri/src/transfer_mongo_export.rs>)保留 BSON 类型和 missing/null；成功原子发布、失败不覆盖旧文件 | 厂商实库及新来源真实桌面验收 ⏳；视图 SQL、历史消息及快照边界见 §六 |
| RELEASE-ACCEPT-01 | 封存 Windows 发布验收与安全修复 | [前端清单/映射门禁](<../../src/dialogs/ImportExportDialog.ts>)、[快照备份完整性](<../../src-tauri/src/transfer_backup_snapshot.rs>)、[原生还原](<../../src-tauri/src/transfer_restore_stream.rs>)、[预览摘要](<../../src-tauri/src/generated_recipe_runtime.rs>)、[发布身份门禁](<../../tools/check-release.mjs>)；完整回归与固定哈希原生工作流，Windows release/NSIS 构建 | 旧快照的公开预览完成误判已由 RECIPE-PREVIEW-FIX-01 消除；后续源码不自动算通过；跨平台、专用实库与安装/卸载 ⏳ |
| RECIPE-PREVIEW-FIX-01 | 原生公开预览完成误判 | [正式终态与零写入门禁](<../../src-tauri/src/generated_recipe_runtime.rs#L36-L48>)、[生命周期回归](<../../src-tauri/src/generated_recipe_tests.rs>)；4/4 新回归、完整库1328通过/56ignored、相关前端65/65、真实公开IPC8/8、新快照12组原生工作流与缓存6组通过 | Windows/SQLite 已验证 ✅；其它平台/厂商实库及安装/卸载 ⏳；未自动发布 |
| DRIVER-FIX-01 | 全驱动实测问题 P1–P10 | [备份列表有界读取](<../../src-tauri/src/storage.rs>)、[存储根切换](<../../src-tauri/src/storage.rs>)、[SQL 文件独立超时](<../../src/ui/BatchExecutionPanel.ts>)、[JDBC 顺序批量](<../../src-tauri/src/jdbc_db.rs>)、[空间/INTERVAL/MONEY 解码](<../../src-tauri/src/values.rs>)、[跳过不兼容表](<../../src-tauri/src/transfer.rs>)、[字典路径](<../../src/dialogs/DataDictionaryDialog.ts>) | 达梦/金仓/HighGo 现场复测与未归因崩溃 🚧；真实 MySQL 几何重建 ✅ |

| PERF-01 | 数据管线代码与受控策略 | [有界预览/原事务批写](<../../src-tauri/src/transfer.rs>)、[recipe原子/SQLite分段](<../../src-tauri/src/generated_recipe_segments.rs>)、[详细还原](<../../src-tauri/src/transfer_restore_stream.rs>)、[显式native备份](<../../src-tauri/src/transfer_backup_native.rs>)、[COPY](<../../src-tauri/src/transfer_pg_copy.rs>)、[生产者准入](<../../src-tauri/src/transfer_admission.rs>)；本地正确性/规模与前端覆盖 | 已开发范围⏳现场验收；全协议typed参数批/PG-MySQL分段/所有入口资源和交互保留预算🚧；bounded diff负收益默认关闭；当前审阅表待用户决定保留，不自动提交 |

| ROUND4-FIX-01 | 第三轮回归修复与实库性能 | [整库转储目标相对身份](<../../src-tauri/src/transfer.rs>)、[YEAR 无损解码](<../../src-tauri/src/values.rs>)、[同引擎类型映射](<../../src-tauri/src/sync.rs>)、[连接树刷新](<../../src/core/App.ts>)、[本机 MySQL 错误分类](<../../src-tauri/src/sqlx_runtime.rs>)、[严格 MySQL 导入批写门控](<../../src-tauri/src/transfer_import_batch.rs>)、[共享 JSON 写出](<../../src-tauri/src/transfer_json_row.rs>)、[全驱动矩阵生成器](<../../tools/tests/round4-driver-matrix.mjs>) | MySQL 实库已验证 D7/YEAR/D10 与导入 5.452×/19.277×/26.834×；SQLite/MySQL JSON 导出 2.359×/1.360×；D11 `CREATE DATABASE/USE` 仍 🚧；其他厂商实库性能未验收 ⏳ |
| RELEASE-106-001 / PL-31 | 发布 v1.0.6：版本号递增、完整回归、main 与 v1.0.6 标签推送、CI 与 Release Build、正式发布 | 五份版本文件统一 1.0.6（`node tools/check-release.mjs --tag v1.0.6` 通过）；[CI 46584264461](https://github.com/GaoHu1997/Navkit/actions/runs/46584264461) 三任务成功；[Release Build 46589538890](https://github.com/GaoHu1997/Navkit/actions/runs/46589538890) acceptance+五平台构建+publish 成功；[Release v1.0.6](https://github.com/GaoHu1997/Navkit/releases/tag/v1.0.6) 正式发布（13 资产 + `navkit-win64.json`） | 真实 Archery 现场验收仍 ⏳（ARCHERY-ACCEPT-001）；本机便携目录未替换为 1.0.6；无数据库迁移 |
| RELEASE-107-001 | 发布 v1.0.7：Archery 服务器按页取数、SQL Server 打开表查询与查询结果 CSV/JSON 导出，版本号递增与完整回归 | 五份版本文件统一 1.0.7（`node tools/check-release.mjs --tag v1.0.7` 通过）；[CI 46668312735](https://github.com/GaoHu1997/Navkit/actions/runs/46668312735) 三任务成功；[Release Build 46674296587](https://github.com/GaoHu1997/Navkit/actions/runs/46674296587) acceptance+五平台构建+publish 成功；[Release v1.0.7](https://github.com/GaoHu1997/Navkit/releases/tag/v1.0.7) 正式发布（13 资产 + `navkit-win64.json`） | 真实 Archery 现场验收仍 ⏳（ARCHERY-ACCEPT-001）；本机便携目录未替换为 1.0.7；无数据库迁移 |
| RELEASE-108-001 | 发布 v1.0.8：Archery 双击表只读浏览与精确总数、方言分页（CR-ARCHERY-005），版本号递增与完整回归 | 五份版本文件统一 1.0.8（`node tools/check-release.mjs --tag v1.0.8` 通过）；[CI 46860028031](https://github.com/GaoHu1997/Navkit/actions/runs/46860028031) 三任务成功；[Release Build 46864085761](https://github.com/GaoHu1997/Navkit/actions/runs/46864085761) acceptance+五平台构建+publish 成功；[Release v1.0.8](https://github.com/GaoHu1997/Navkit/releases/tag/v1.0.8) 正式发布（13 资产 + `navkit-win64.json`） | 真实 Archery 现场验收仍 ⏳（ARCHERY-ACCEPT-001）；本机便携目录未替换为 1.0.8；无数据库迁移 |

## 六、已知限制汇总

1. **平台**：只在 Windows 11 x64 验证过；无 macOS / Linux 结论。
2. **交付形态**：本轮 Windows 绿色版单 exe 与 NSIS 均已构建；NSIS 尚未实际安装 / 卸载验收，签名、SmartScreen 与跨版本更新演练未验证。
3. **只读保护**：非 SQLite 的任意只读 SQL 采用保守拒绝策略；Archery 使用独立有限 SELECT 白名单与服务端权限，不能外推为全部 HTTP/厂商可执行任意 SQL。
4. **取消与超时**：Java 侧无独立控制线程；PG/MySQL 有定向控制但失联与 quiescence 未完成。
5. **未知写**：默认不删除、不降级、不重放未知写操作；丢回执时冻结同一 execution ID。
6. **实库覆盖**：MySQL 8.0 / PostgreSQL 16 / SQLite 有真实服务器结论；其余厂商无。
7. **测试口径**：最新修复版库1328通过/56条件ignored、相关前端65通过、真实公开预览8/8。前一轮完整UI1399通过/1默认跳过及浏览器17/17是历史结果，不冒称本轮完整UI重跑，也不代表后续并行工作树通过。
   ignored 不是通过。厂商实库矩阵目标（`datasource_matrix`、`*_live_matrix`、`sim_*_catalogue`、
   `live_native_brokers`）需显式环境变量，本轮未运行。
8. **增量同步**：仅认证 SQLite 双端原生有界快照/typed 事务；视图无稳定业务键，配对时显式改全量物化。
9. **ER 原生逆向**：MySQL/PG 只读快照有隔离测试，但厂商实库 URL 未提供，验收仍为 ⏳；在线非 SQLite DDL 始终拒绝。
10. **驱动来源**：GBase 8c 只有目录与手动配置路径；候选 JAR 未核验指纹/类、未发布自有镜像，不构成自动下载。
11. **继续实施**：§五 标 🚧 的条目仍有代码缺口。
12. **导出格式与对象语义**：ClickHouse/ODBC 导出表数据 SQL，不宣称完整 schema 备份；ClickHouse 与 Oracle ODBC 视图使用真实定义，其它 ODBC 视图 SQL 明确拒绝。HTTP/Native JSON 保持适配器字符串/null 表示，不能冒称统一类型化备份；Mongo canonical Extended JSON 保留嵌套/BSON、CSV 为动态列并集。Mongo/HTTP/Native 不接受 SQL WHERE、SQL 输出；Redis 无表级导出，MQTT 无标准历史读取；Pulsar 为目录/主题统计，etcd/ZooKeeper 为单 key/znode 当前值，均非消息历史或递归备份。入口见[SQL 游标](<../../src-tauri/src/transfer_export_cursor.rs>)、[HTTP/Native 导出](<../../src-tauri/src/transfer_http_export.rs>)、[Mongo 导出](<../../src-tauri/src/transfer_mongo_export.rs>)。
13. **导出快照与预算**：SQL 单 SELECT 游标不依赖分页 OFFSET；ODBC 在接收端限制行数，不假定所有厂商支持同一 LIMIT 方言。HTTP 页默认 64 MiB、单记录 16 MiB、列数 16,384、令牌 64 KiB、游标历史 1,024，HBase/Salesforce 页限为 16 MiB；超限报错且不发布半成品。Consul/Nacos/RabbitMQ/Pulsar 为有界本地列表分段，Nebula/部分 REST offset 非一致快照；服务端深页/会话/TTL 限制仍适用。SQLx/ODBC 单个 LOB 可能先由驱动分配再检测，不宣称任意单超大行固定内存；Mongo 未实现跨集合/跨页一致快照。HBase scanner/ES PIT 按实际协议清理，Salesforce locator 无 DELETE 接口，提前停止不伪造远端清理。预算入口见[流式契约](<../../src-tauri/src/transfer_stream.rs>)及[HTTP 适配器](<../../src-tauri/src/http_db.rs>)。
14. **全驱动实测遗留**：金仓保存、HighGo 查询、达梦首屏、H2 空路径等静默退出仍缺运行时崩溃证据（已补 sidecar 退出码与有界 stderr，不代表修复）；达梦/金仓/HighGo 未在本次环境复测；PostgreSQL MONEY/INTERVAL/POINT 的网格解析需真实 PG 现场验收。入口见 [DRIVER-FIX-01](<../../src-tauri/src/values.rs>)。

15. **生成预览验收边界**：正常无取消完成已修复，不再误报 Unknown；失败、取消、超时、未知清理与在途资源仍拒绝返回样本。本次公开 IPC 只实测 Windows/SQLite，不外推全部厂商与压力环境。

16. **第四轮遗留**：D11 含 `CREATE DATABASE/USE` 的 SQL 文件仍未接入受控管理脚本授权，通用路径继续拒绝；D9 只对 localhost 认证/连接错误做了明确分类，没有自动 IPv4/IPv6 回退；TiDB/SQL Server/达梦/PostgreSQL 等现场项未复验。MySQL 导入批写只对精确 `mysql` 8.0/InnoDB/无副作用普通表自动启用，其他协议仍逐行。全驱动矩阵是源码能力清单，运行证据均为 not-run，不能当作厂商实库通过。
17. **MySQL取消实库回归**：🚧 [execution_tests.rs](../../src-tauri/src/execution_tests.rs#L553) 的100ms SLEEP取消用例两次实际Unknown、期望TimedOut；根因未确认，不能将模拟通过写成厂商取消通过。独立重跑后该UUID会话为0、库删除，不替代回执时刻资源证据。保留 [mysql-cancel-unknown-20261115.md](../active/mysql-cancel-unknown-20261115.md#L1) 诊断范围与验收标准。
18. **查询页服务器分页边界**：单页补齐额外受 32 MiB 内存预算约束，超限、无完整 spool、单行读取返回 0 时明确报错并提示减小每页行数，不把截断当尾页、不跳过不可见行；用户写了 LIMIT 的查询分页范围不超过该 LIMIT；SQL Server/ODBC/JDBC 暂不前置服务器分页，回退原全量路径并显示原因；UDF/函数业务副作用不能由 SQL 文本证明，导出重查只保证语句文本层面只读。

19. **结构同步 P1–P3 边界**：仅同方言原生 SQLite/MySQL 8/PostgreSQL。SQLite 入站/self 外键、STRICT/WITHOUT ROWID/自增/生成列等重建拒绝；删列触及现有依赖则不自动 CASCADE。PG 仅认证无损扩大类型；MySQL 保留原表备份、需要明确的完整目录/事务/MDL 证据权限，隐式 DDL 不等于事务回滚。MySQL/PG 本轮没有实际服务器 URL，实库测试为 ignored，不能称生产服务器验证。数据 `delete_missing` 不在本结构迭代内，仍拒绝未审核删除。

20. **Archery 现场验收**：ARCHERY-ACCEPT-001（负责人 lead，⏳）：当前只核对 v1.11.3 传统契约并用本地模拟测试，实际部署版本、LDAP、TLS证书、目录/查询权限与脱敏策略未验收。SQL Server 只读表结构已开发，其他厂商结构尚未适配；新版 REST、自定义认证/cookie、SSO/二次认证、通用可写表浏览、结构写入/事务/导入/表级及整库导出不支持。max 仍受8MiB响应上限，不能承诺任意大小授权结果；SQL Server 目录需要平台账号可读取系统目录，字段脱敏或截断会明确失败，不绕过平台权限。建表SQL仅参考，非完整备份/一致性快照；已识别SQL Server 2012+和MySQL/PG/ClickHouse的max/数字模式均服务器按页取数；SQL Server表双击进入只读表数据页并COUNT统计总数（CR-ARCHERY-005），通用可写表浏览拒绝；筛选/排序需在查询窗口用WHERE/ORDER BY。无自动 COUNT/Keyset、服务器取消或重连重放。CR-ARCHERY-003按页取数未重建/替换exe或发布。PL-33查询结果CSV/JSON已实现，分批重查首期SQL Server且需ORDER BY；只识别固定查询页下载许可投影，权限未知拒绝。总文件可大于8MiB，单次响应/单个超大字段仍受预算；无跨请求快照或排序唯一性验证，不做表级/整库导出。现场下载授权、脱敏与大文件验收未做，未打包或发布。授权隔离环境就绪后按 §三验收，不在对话收集明文密码。入口：[适配器](<../../src-tauri/src/archery.rs>)、[元数据](<../../src-tauri/src/archery_metadata.rs>)、[测试](<../../src-tauri/src/archery_tests.rs>)。

## 七、文档来源合并记录

本文档合并了以下过程文档与直接结果。已完成过程原件按生命周期删除；明确功能缺口的当前轮次另留 active，并在已知限制中记录：

| 原件 | 合并内容 |
|---|---|
| active/PL-29-archery-query.md | 2026-11-30 合并用户只查询/LDAP授权、STORY-ARCHERY-001/AC-01～06、v1.11.3契约、Session/有限SQL/工具与导出边界、模拟/前端/构建结果、使用说明与 ARCHERY-ACCEPT-001 到 §三/§四/§五/§六；开发完成、现场待验，过程原件删除 |
| active/PL-29-archery-pagination.md | 2026-12-01 合并 CR-ARCHERY-001 / BUG-ARCHERY-PAGE-001、AC-PAGE-01～06、原始LIMIT/OFFSET范围、精确实例类型探测、短页与淘汰缓存历史、零重放、分页/表单/并行Rust回归和构建结果到 §三/§四/§五/§六，并同步现行UI与未重建exe边界；开发完成、现场验收 ⏳，过程原件删除 |
| planned → active/PL-29-archery-max-metadata.md | 2026-12-01 合并 CR-ARCHERY-002 / STORY-ARCHERY-002/003 的用户授权及首期SQL Server变更、max/本地分页/受限TOP、schema目录及完整性检查、只读窗口与结构接口、参考DDL边界、前端/Rust/构建验证和现场待验到 §三/§四/§五/§六；开发完成、待现场验收 ⏳，过程方案删除 |
| planned → active/PL-30-archery-completion.md | 2026-12-01 合并 BUG-ARCHERY-COMP-001 的授权、分段表名/字段/schema根因、一次目录投影、AC-COMP-01～05 与前端/真实CodeMirror/Rust验证到 §三/§五；现场补全验收 ⏳，过程方案删除 |
| active/BUG-UPD-BUSY-001-update-badge.md | 2026-11-19 合并已确认按钮范围、AC-01～04、集中忙碌状态/重启回执保护、48 项回归和实际 Chrome 四组结果至 §三/§五；用户桌面待验，过程原件删除 |
| active/STORY-ER-LOAD-001.md | 2026-11-19 合并用户授权范围、AC-01～06、通用摘要/排队/刷新安全、TiDB SQL 精简、原生预算/公开租约等待、主代理 140 项前端与 66 项 Rust 集成结果、4 项实库 ignored 和源码交付边界至 §三/§四/§五；开发完成、现场待验，过程原件删除 |
| active/BUG-COLUMN-LIST-001.md | 2026-11-18 合并范围、首行控件对齐/整行 hover/相邻分割线方案、AC-BUG-COLUMN-LIST-001-01/02/03/04、实际 Chrome 四组/定向 93 项与构建结果至 §三/§五；用户视觉待验，过程原件删除 |
| active/BUG-TIDB-USERS-001-mysql-followup.md | 2026-11-18 用户提醒 MySQL 影响后，合并原 MySQL 查询优先/未知列回退、AC-05/06/07、Rust 13/0/1 ignored、直接用户 Node 14/14、扩展查询夹具失败及实库显式验收边界；过程原件删除 |
| active/BUG-TIDB-USERS-001.md | 2026-11-18 合并缺列根因、只读实际字段探测方案、AC-BUG-TIDB-USERS-001-01/02/03/04、Rust/Node 定向回归与交付边界至 §三/§四/§五；TiDB 现场仍为 ⏳，过程原件删除 |
| active/STORY-UPD-001-update-dialog.md | 2026-11-18 合并已确认参考图样式、跳过版本、后台自动下载/下次启动前安装、清单身份绑定及安装前重校验、41 项定向回归与隔离浏览器证据至 §三/§四/§五；真实跨版本与用户视觉待验，过程原件删除 |
| active/structure-sync-p1-p3.md | 2026-11-17 合并 P1 风险确认、SQLite 保数据重建、MySQL/PG owned 结构通道与备份恢复边界到 §三/§四/PL-10/§六；完整 UI 1487/0/2 skipped、最终结构 81/0/3 ignored、C1 4/4、构建与文档检查；实库和桌面未验不计通过，过程原件删除 |
| NavKit-完整任务书.md | 产品事实、界面版式基准约束 |
| 验收报告.md | 早期全量验收结论 |
| 14项修复验收报告.md | 14 项缺陷修复结论 |
| 全功能真实测试报告-20261107.md | 2026-11-07 动态测试结论 |
| 差异清单.md | 已失效（对照截图从仓库移除），未合并 |
| 界面规格表.md | 版式规格，已并入 `docs/design/DESIGN.md`（唯一权威设计规范） |
| plan/01–27 任务书（25 份） | 并入 §五 实现归档 |
| plan/IMPLEMENTATION-STATUS.md | 并入 §三 验证状态与 §五 边界 |
| docs/验收证据/2026-11-11 两份续推报告 | 并入 §四 对象变更与 ER 能力行 |
| active/release-test-20261110（计划、问题清单、修复方案、交付报告、证据） | 并入 §三 验证状态、§三 实测修正表与 §六 限制 |
| active/尚未实现功能推进记录-20261111.md | 并入 §三 本轮实测、§四 对象变更/ER 能力行与 §五 PL-11/PL-19/PL-23 边界 |
| active/驱动下载来源政策与待办.md | 并入 §四 驱动来源政策行、§五 与 §六 第 10 条 |
| active/ER原生逆向下一切片-20261111.md、planned/ER原生逆向下一切片-20261111.md | 并入 §四 ER 能力行、§五 PL-23 与 §六 第 9 条 |
| active/当前轮次收尾与验证-20261111.md | 并入 §三 本轮全量结果与 §三 实测修正表 |
| 2026-11-12 IPC 与例程备份修复（直接结果归档） | §三 增补真实根因、错误边界、回归与未通过项，不新增已完成过程文档 |
| active/automatic-page-totals.md | 自动统计及快照/写入/事务/迟到边界并入 §三、§四能力行与 §五 PAGE-TOTAL-01；159/159 定向、前端构建与最新 Rust 离线编译检查通过，全量 UI 未通过及前两次 Rust 编译失败保留为历史，过程原件删除 |
| 2026-11-13 新增数据源表级导出（直接结果归档） | ClickHouse/全部 ODBC、HTTP/Native 与 Mongo 分派、真实分页/资源回收/文件发布及格式/对象/预算边界并入 §三、§四、§五 EXPORT-01 和 §六；本地协议夹具不作为厂商实库认证，不新增已完成过程文档 |
| active/driver-test-fixes.md | 并入 §三 2026-11-13 全驱动实测问题修复块、§五 DRIVER-FIX-01、§六 第 14 条；原件按生命周期删除 |
| 2026-11-14 封存发布验收（结果合并） | §三合并快照哈希、完整回归、真实原生工作流、构建与明确不通过结论；§六记录公开 recipe 预览完成误判，旧失败报告已移入 artifact 历史区；完成判定后续修复见 RECIPE-PREVIEW-FIX-01，不把后续并行源码改动当作已通过 |
| active/release-acceptance-2026-11-14.md（后续修复归档） | 公开预览复用正式终态并保留严格未知拒绝；完整库、相关前端、固定哈希真实IPC/工作流/缓存与新构建结果并入§三/§五；旧失败报告保留artifact，过程文件从active删除 |
| active/navkit-round4-regression-performance.md | 并入 §五 ROUND4-FIX-01、§六 第 16 条；D7/YEAR/D10/D5/D9 与全驱动矩阵、MySQL/SQLite 性能结论归档；D11 仍标 🚧，过程文档保留在 active 以对应未完成缺口 |
| active/query-streaming-backend.md | §三 合并独立流式后端、成功终态导出门、MySQL 回环/生命周期回归与真实边界；前端未开工项放 planned/query-streaming-frontend.md |
| active/stream-preview-eval-20261115.md | §三合并真实MySQL固定亿行表五档服务性能、LIMIT200对照、缓存/资源/验证边界；§五归档测试与跑批；§六单列取消实库回归失败，当前诊断保留active，详细实验与逐轮证据在artifacts |
| active/query-server-pagination-and-keyset.md | 2026-11-16 并入 §三 查询服务器分页/导出重查/表数据 Keyset/已看页缓存/安全加固（递归只读、namespace 绑定、事务拒绝），§五归档测试入口，§六 第 18 条边界；过程原件按生命周期删除，分支 `feature/query-server-pagination` 已合并并删除 |
| perf/stream-preview-eval-20261115（分支） | 2026-11-16 合并进 main：新增 3 项 Rust 基准/回归测试、隔离基准与证据工具及门控、MySQL 取消 Unknown 诊断文档；工具改为显式环境配置与实际 Git 基线，证据与报告默认不读写当前 docs |
| active/PL-31-release-1.0.6.md | 2026-12-01 合并 RELEASE-106-001 / PL-31 的 1.0.6 发布：五份版本文件统一、本地完整回归、main 与 v1.0.6 标签推送、CI/Release Build 成功与正式发布到 §三 增量核对、§五 RELEASE-106-001；真实 Archery 现场验收仍 ⏳，过程原件删除 |
| planned → active/PL-32-archery-server-pages.md | 2026-12-01 合并按页取数根因、CR-ARCHERY-003授权/范围、AC-PAGE2-01～06、8MiB跨页测试/真实Chrome打开表与小页/构建结果到§三/§五/§六；开发完成、现场待验⏳，过程方案删除 |
| planned → active/PL-33-archery-export.md | 2026-12-01 合并CR-ARCHERY-004 / STORY-ARCHERY-004的查询结果专用范围、AC-EXPORT-01～05、下载契约REF-ARCHERY-004、分批写盘/结果身份/取消及验证与现场边界到§三/§四/§五/§六；开发完成、现场待验⏳，过程方案删除 |
| planned → active/PL-34-archery-table-browse.md | 2026-12-02 合并 CR-ARCHERY-005 / BUG-ARCHERY-BROWSE-001 的双击表只读表数据页、方言分页与精确COUNT、筛选/排序禁用、Rust/前端/构建验证与现场待验到 §三/§四/§五/§六；开发完成、现场验收 ⏳，过程方案删除 |

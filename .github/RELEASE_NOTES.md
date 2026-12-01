# NavKit 1.0.6

版本号 `1.0.6`。本次发布由 GitHub Actions 自动构建，覆盖 Windows（x64 / ARM64）、macOS（Apple Silicon / Intel）与 Ubuntu（x64）。

`1.0.6` 延续 Archery 查询平台只读连接，新增 **max 行数模式、SQL Server 只读表结构与查询补全**，
并修复连接窗口的回归测试环境。`1.0.5` 曾触发构建但未通过验收门禁，未发布安装包；从 `1.0.4` 升级也包含 Archery 连接与分页能力。
完整能力边界见[产品状态说明](https://github.com/GaoHu1997/Navkit/blob/v1.0.6/docs/completed/PRODUCT-STATE.md)。

---

## 一、命名与下载

所有产物统一命名为：**`NavKit-<版本>-<系统>-<架构>-<类型>.<扩展名>`**

| 系统 | 架构 | 安装包 | 免安装便携版 |
|---|---|---|---|
| Windows | x64 | `NavKit-1.0.6-windows-x64-installer.exe` | `NavKit-1.0.6-windows-x64-portable.zip`（附单文件 `...-portable.exe`） |
| Windows | arm64 | `NavKit-1.0.6-windows-arm64-installer.exe` | `NavKit-1.0.6-windows-arm64-portable.zip`（附单文件 `...-portable.exe`） |
| macOS | arm64 | `NavKit-1.0.6-macos-arm64-installer.dmg` | `NavKit-1.0.6-macos-arm64-portable.zip` |
| macOS | x64 | `NavKit-1.0.6-macos-x64-installer.dmg` | `NavKit-1.0.6-macos-x64-portable.zip` |
| Linux | x64 | `NavKit-1.0.6-linux-x64-installer.deb` | `NavKit-1.0.6-linux-x64-portable.AppImage` |

> 版本号与架构以实际文件名与构建产物为准。免安装版解压即用，不写注册表、不写系统目录。

### 从旧版升级

1. **可直接覆盖升级**：解压新版本目录，用新 `NavKit`（或 `.app` / `.AppImage`）覆盖旧版本即可。
2. **务必保留 `data/` 目录**：连接、密码密钥、收藏、任务与备份都存放在程序同目录的 `data/` 中，升级**不会**删除它们。
   切勿删除 `data/key.bin`，否则已保存的连接密码将无法解密。
3. **数据格式兼容**：1.0.6 未引入破坏性数据格式变更，旧版创建的 `data/` 可直接被 1.0.6 读取。

---

## 二、主要改动

### 1. Archery 只读查询连接（新增）

- 新建连接选择 **Archery**：填完整平台根 URL（可带部署前缀与端口）、LDAP 账号密码、实例名、
  可选默认库与每次请求行数（1–10000 或 max，默认 1000）。
- 登录经平台 `authenticate/` 完成，**不直连目标数据库、不走 LDAP 直连**；会话只保存在内存，
  密码沿用既有本地 AES-256-GCM 加密渠道，留空则保留原密文。
- 目录读取平台实例与其库/表资源；实例名由用户手动填写并与平台入口绑定，可切换默认库。
- **强制只读**：关闭事务、表数据浏览、自动 COUNT/Keyset、数据导入与文件导出；
  表设计/修改/表浏览工具一并禁用；SQL Server 可打开独立的只读结构窗口，仍可本地保存查询。
- 网络侧 HTTPS 严格证书校验，禁重定向、代理与自动重试；响应体上限 8 MiB，
  登录失效、拒绝或超时**不自动重放 SQL**。

### 2. SQL 分页

- 查询窗口支持分页：保留你在 SQL 里写的原始 `LIMIT` / `OFFSET` 范围，每页取客户端每页条数、
  连接行数上限与剩余范围的**最小值**；偏移超出原范围直接拒绝，原范围取完不再发送 SQL。
- 通过平台 `group/user_all_instances/` 读取实例类型，**仅为 MySQL / PostgreSQL / ClickHouse** 生成
  `LIMIT` / `OFFSET`；类型未知、重复或无权读取时，回退为一次有限查询并说明原因，不猜测。
- 各页共享同一会话与命名空间；平台返回短页时按实际行数前进，上一页记忆访问起点；
  旧页重查行数变化且后续起点不连续时，清除后续历史并重建路径。
- 总数未知，**不会自动 COUNT 或 Keyset**；页脚显示「本页 N 行（平台限制，总数未知）」，
  单次回退结果标注「本次返回 N 行（受平台限制，非全量）」。
- 建议为分页查询使用稳定的 `ORDER BY`；各页不是一致性快照。

### 3. max 与 SQL Server 只读结构

- 行数填 `max` 时由平台按账号授权决定返回上限，在本次返回结果内本地分页；仍受 8 MiB 响应上限约束。
- SQL Server 查询使用受限 `TOP` 与本地分页；目录区区分 schema，支持查看字段、主键、索引、约束和建表参考 SQL。
- 结构窗口只展示当前账号可见目录，明确提示权限、脱敏、截断及不支持的元数据；参考 SQL 不作为完整备份。
- SQL Server 查询补全覆盖表、字段、schema 与别名，正确处理含点号、保留字及右方括号的名称。

### 4. 修复

- 修复初版错误禁用 `OFFSET` 与查询分页的问题（BUG-ARCHERY-PAGE-001）。
- 修复测试连接后当前按钮被禁用时焦点丢失到窗口 body、`Esc` 无法关闭对话框的问题。
- 修复分页缓存被淘汰后，旧页重查行数变化导致历史起点错位的问题。
- 修复 Archery 查询补全的限定名解析与字段提示（BUG-ARCHERY-COMP-001）。
- 补齐连接窗口测试环境的 DOM 与 Archery 依赖，保持完整 UI 回归和发布验收门禁。

---

## 三、系统要求与校验

与 1.0.4 相同：Windows 10/11（需 WebView2）、macOS 11+、Ubuntu 22.04+；
安装包与便携版不内置数据库驱动，首次连接按需下载。
每个产物均为 CI 构建生成，可自行计算 SHA-256 比对；更新清单 `navkit-win64.json` 内也带有 SHA-256。

### 已知限制

- Archery 目前只核对官方 **v1.11.3 传统 Session 契约**并以本地模拟测试验证；真实部署版本、
  LDAP、TLS 证书、目录/查询权限与脱敏策略仍需在授权环境现场验收（ARCHERY-ACCEPT-001）。
- 不支持新版 REST 接口、自定义认证/cookie、SSO 或二次认证；只读表结构首期仅支持 SQL Server；不支持表数据浏览、
  写入/事务、导入与文件导出；SQL 分页不是全厂商支持，max 与 SQL Server 使用本地分页。
- 其余产品边界与已知限制请查阅 [PRODUCT-STATE.md](https://github.com/GaoHu1997/Navkit/blob/v1.0.6/docs/completed/PRODUCT-STATE.md)。

---

如果发现问题，欢迎在 [Issues](https://github.com/GaoHu1997/Navkit/issues) 反馈。

# NavKit 1.0.7

版本号 `1.0.7`。本次发布由 GitHub Actions 自动构建，覆盖 Windows（x64 / ARM64）、macOS（Apple Silicon / Intel）与 Ubuntu（x64）。

`1.0.7` 聚焦 Archery 查询体验：**服务器真正按页取数**（含 `max` 模式）、**SQL Server 表可直接打开查询**，
并新增**查询结果 CSV/JSON 分批导出**（总文件可超过单次 8 MiB 响应上限）。
完整能力边界见[产品状态说明](https://github.com/GaoHu1997/Navkit/blob/v1.0.7/docs/completed/PRODUCT-STATE.md)。

---

## 一、命名与下载

所有产物统一命名为：**`NavKit-<版本>-<系统>-<架构>-<类型>.<扩展名>`**

| 系统 | 架构 | 安装包 | 免安装便携版 |
|---|---|---|---|
| Windows | x64 | `NavKit-1.0.7-windows-x64-installer.exe` | `NavKit-1.0.7-windows-x64-portable.zip`（附单文件 `...-portable.exe`） |
| Windows | arm64 | `NavKit-1.0.7-windows-arm64-installer.exe` | `NavKit-1.0.7-windows-arm64-portable.zip`（附单文件 `...-portable.exe`） |
| macOS | arm64 | `NavKit-1.0.7-macos-arm64-installer.dmg` | `NavKit-1.0.7-macos-arm64-portable.zip` |
| macOS | x64 | `NavKit-1.0.7-macos-x64-installer.dmg` | `NavKit-1.0.7-macos-x64-portable.zip` |
| Linux | x64 | `NavKit-1.0.7-linux-x64-installer.deb` | `NavKit-1.0.7-linux-x64-portable.AppImage` |

> 版本号与架构以实际文件名与构建产物为准。免安装版解压即用，不写注册表、不写系统目录。

### 从旧版升级

1. **可直接覆盖升级**：解压新版本目录，用新 `NavKit`（或 `.app` / `.AppImage`）覆盖旧版本即可。
2. **务必保留 `data/` 目录**：连接、密码密钥、收藏、任务与备份都存放在程序同目录的 `data/` 中，升级**不会**删除它们。
   切勿删除 `data/key.bin`，否则已保存的连接密码将无法解密。
3. **数据格式兼容**：1.0.7 未引入破坏性数据格式变更，旧版创建的 `data/` 可直接被 1.0.7 读取。

---

## 二、主要改动

### 1. 服务器真正按页取数（CR-ARCHERY-003 / BUG-ARCHERY-PAGE-002）

- 已识别的 **SQL Server 2012+、MySQL / PostgreSQL / ClickHouse**，其 `max` 与数字行数模式都改为**服务器按页取数**：
  每次只取当前页，不再先把整次结果取回再在本地分页。
- SQL Server 使用 `OFFSET / FETCH` 并合并你写的 `TOP` 或原有范围；保留 `ORDER BY` 与标识符大小写，
  避免服务端对缺省排序的语句做有损改写。`max` 仍发送 `limit_num=0`，由平台按账号/库表授权决定上限。
- 查询运行条新增**「每次取」**（1 / 10 / 50 / 100 / 200 / 500 / 1000 / 2000，默认 200）：
  可在执行前选择、失败后保留；修改不会自动重跑，需手动执行。结果页改变每页大小会从首页重新查询。
- 单次响应仍受 **8 MiB** 限制；超限时明确提示减少每页行数或字段，失败不自动重放，后页失败保留已取回页。
- 页脚仍为「本页 N 行（平台限制，总数未知）」，**不自动 COUNT / Keyset**；各页不是一致性快照。

### 2. SQL Server 直接打开表查询

- 对象页对 SQL Server 表提供**「查询数据」**或双击打开，进入只读查询页执行同一条分页链路。
- 打开前读取真实数据库 / schema / 表与字段，生成**显式字段投影与主键排序**；
  无主键时提示顺序边界；目录读取失败时不发送数据 SQL；重复打开已有页不自动重查。
- 仍**不进入可写表网格**；结构修改、通用可写浏览、事务、导入继续拒绝。

### 3. 查询结果 CSV / JSON 导出（PL-33 / CR-ARCHERY-004）

- 仅开放查询页**当前选中结果集**的 **CSV / JSON** 导出（不提供对象树、表级/整库、DDL、SQL INSERT、XLSX）。
- 按每批 1–2000 行**分批写盘**，不把全量结果堆在内存，也不全部送到前端；**总文件可以超过 8 MiB**。
- 完整缓存直接导出、不重跑数据 SQL；服务器分页结果按**执行时的原 SQL** 重新分批查询，
  首期要求 SQL Server 查询包含 `ORDER BY`，会提示建议唯一排序（不验证唯一性）。
- 保留原 `TOP` / `FETCH` / 范围与你的最多行数；短页按实际行数推进，空页或达到上限即结束。
- 沿用同一平台会话并复核查询页**下载许可**，拒绝或未知即停止；失败或取消不发布半成品、不覆盖已有文件，
  不自动缩页或重放 SQL。执行中显示已写行数、文件字节下界与取消入口，不伪造百分比。

### 4. 兼容与边界

- 查询补全、只读结构窗口、只读连接与既有 `data/` 配置保持兼容；本次无数据库迁移、无新增依赖。
- 真实 Archery / SQL Server 部署版本、LDAP、TLS、权限、脱敏与下载许可仍需在授权环境现场验收（ARCHERY-ACCEPT-001）。

---

## 三、系统要求与校验

与 1.0.6 相同：Windows 10/11（需 WebView2）、macOS 11+、Ubuntu 22.04+；
安装包与便携版不内置数据库驱动，首次连接按需下载。
每个产物均为 CI 构建生成，可自行计算 SHA-256 比对；更新清单 `navkit-win64.json` 内也带有 SHA-256。

### 已知限制

- Archery 目前只核对官方 **v1.11.3 传统 Session 契约**并以本地模拟测试验证；真实部署版本、
  LDAP、TLS 证书、目录/查询权限、脱敏策略与下载许可仍需在授权环境现场验收（ARCHERY-ACCEPT-001）。
- 不支持新版 REST 接口、自定义认证/cookie、SSO 或二次认证；只读表结构首期仅支持 SQL Server；
  通用可写表浏览、写入/事务、导入、表级与整库导出继续拒绝。
- 查询结果分批导出**没有跨请求一致性快照**，并发更新下可能出现重复或漏行；单次响应与单个超大字段仍受预算约束。
- 其余产品边界与已知限制请查阅 [PRODUCT-STATE.md](https://github.com/GaoHu1997/Navkit/blob/v1.0.7/docs/completed/PRODUCT-STATE.md)。

---

如果发现问题，欢迎在 [Issues](https://github.com/GaoHu1997/Navkit/issues) 反馈。

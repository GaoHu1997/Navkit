# NavKit 1.0.8

版本号 `1.0.8`。本次发布由 GitHub Actions 自动构建，覆盖 Windows（x64 / ARM64）、macOS（Apple Silicon / Intel）与 Ubuntu（x64）。

`1.0.8` 改善 Archery 的日常浏览：**双击表直接打开只读表数据页**（此前会跳到查询页），并在打开后**后台统计精确总行数**，不再显示“总数未知”。
完整能力边界见[产品状态说明](https://github.com/GaoHu1997/Navkit/blob/v1.0.8/docs/completed/PRODUCT-STATE.md)。

---

## 一、命名与下载

所有产物统一命名为：**`NavKit-<版本>-<系统>-<架构>-<类型>.<扩展名>`**

| 系统 | 架构 | 安装包 | 免安装便携版 |
|---|---|---|---|
| Windows | x64 | `NavKit-1.0.8-windows-x64-installer.exe` | `NavKit-1.0.8-windows-x64-portable.zip`（附单文件 `...-portable.exe`） |
| Windows | arm64 | `NavKit-1.0.8-windows-arm64-installer.exe` | `NavKit-1.0.8-windows-arm64-portable.zip`（附单文件 `...-portable.exe`） |
| macOS | arm64 | `NavKit-1.0.8-macos-arm64-installer.dmg` | `NavKit-1.0.8-macos-arm64-portable.zip` |
| macOS | x64 | `NavKit-1.0.8-macos-x64-installer.dmg` | `NavKit-1.0.8-macos-x64-portable.zip` |
| Linux | x64 | `NavKit-1.0.8-linux-x64-installer.deb` | `NavKit-1.0.8-linux-x64-portable.AppImage` |

> 版本号与架构以实际文件名与构建产物为准。免安装版解压即用，不写注册表、不写系统目录。

### 从旧版升级

1. **可直接覆盖升级**：解压新版本目录，用新 `NavKit`（或 `.app` / `.AppImage`）覆盖旧版本即可。
2. **务必保留 `data/` 目录**：连接、密码密钥、收藏、任务与备份都存放在程序同目录的 `data/` 中，升级**不会**删除它们。
   切勿删除 `data/key.bin`，否则已保存的连接密码将无法解密。
3. **数据格式兼容**：1.0.8 未引入破坏性数据格式变更，旧版创建的 `data/` 可直接被 1.0.8 读取。

---

## 二、主要改动

### 1. 双击表打开只读表数据页（CR-ARCHERY-005 / BUG-ARCHERY-BROWSE-001）

- 双击 Archery 表（或对象菜单「打开表」）现在打开**普通只读表数据页**，不再跳到查询 SQL 页；分页、翻页沿用既有表数据页交互。
- 打开时按实例方言生成分页查询：**SQL Server 使用 `OFFSET/FETCH`**，**MySQL / PostgreSQL / ClickHouse 使用 `LIMIT/OFFSET`**；
  按真实字段投影读取，跳过模式与数据均受平台权限、审计与脱敏约束。
- 表在打开时校验真实数据库 / schema / 表身份；目录读取失败不发送数据查询；连接变更后的迟到结果丢弃。

### 2. 打开后统计精确总行数

- 表数据页首屏先显示当页数据，随后**后台发送一次精确 `COUNT`** 补全总行数，页脚从「总行数未知」更新为真实总数与总页数。
- `COUNT` 与取数复用同一平台 Session 与权限/脱敏/审计路径；统计失败时明确提示，不伪造总数、不自动反复重试。

### 3. 只读边界保持不变

- 表数据页仍是**只读浏览**：**筛选、排序**入口禁用并提示改用查询窗口的 `WHERE` / `ORDER BY`；
  编辑、写入、事务、导入、表级/整库导出继续拒绝。
- 查询页的结果 CSV/JSON 导出（1.0.7 起）不受影响，仍在查询页使用。

### 4. 兼容与边界

- 复用既有连接、会话、分页与表数据页组件；本次无数据库迁移、无新增依赖。
- 真实 Archery / SQL Server 部署版本、LDAP、TLS、表浏览权限、`COUNT` 授权与脱敏仍需现场验收（ARCHERY-ACCEPT-001）。

---

## 三、系统要求与校验

与 1.0.7 相同：Windows 10/11（需 WebView2）、macOS 11+、Ubuntu 22.04+；
安装包与便携版不内置数据库驱动，首次连接按需下载。
每个产物均为 CI 构建生成，可自行计算 SHA-256 比对；更新清单 `navkit-win64.json` 内也带有 SHA-256。

### 已知限制

- Archery 目前只核对官方 **v1.11.3 传统 Session 契约**并以本地模拟测试验证；真实部署版本、
  LDAP、TLS 证书、目录/查询权限、表浏览 `COUNT` 授权与脱敏策略仍需在授权环境现场验收（ARCHERY-ACCEPT-001）。
- 表数据页只读，筛选/排序需在查询窗口使用 `WHERE` / `ORDER BY`；表级与整库导出、写入/事务/导入继续不支持。
- 精确总数依赖平台允许 `COUNT`；平台收紧或拒绝时明确提示，不伪造总数。
- 其余产品边界与已知限制请查阅 [PRODUCT-STATE.md](https://github.com/GaoHu1997/Navkit/blob/v1.0.8/docs/completed/PRODUCT-STATE.md)。

---

如果发现问题，欢迎在 [Issues](https://github.com/GaoHu1997/Navkit/issues) 反馈。

export interface ArcheryConnectionParams {
  instanceName: string;
  queryLimit: string;
}

export interface ArcheryTableMetadata {
  database: string;
  schema: string;
  table: string;
  sections: { title: string; sql: string; columns: string[]; rows: (string | null)[][] }[];
  ddl: string;
  warnings: string[];
  columns: import("./types").ColumnInfo[];
}

/** 只使用服务端核对的SQL Server关系身份和可见字段，不拼接用户SQL片段。 */
export function archeryTableQuery(metadata: ArcheryTableMetadata): string {
  const quote = (name: string) => {
    if (!name || /[\u0000-\u001f\u007f]/.test(name)) throw new Error("表或字段名称无效");
    return `[${name.replaceAll("]", "]]")}]`;
  };
  if (!metadata.columns?.length) throw new Error("没有可见字段，无法生成查询");
  const projection = metadata.columns.map(column => quote(column.name)).join(", ");
  const primary = metadata.columns.filter(column => column.primary_key).map(column => quote(column.name));
  return `SELECT ${projection} FROM ${quote(metadata.schema)}.${quote(metadata.table)}${primary.length ? ` ORDER BY ${primary.join(", ")}` : ""};`;
}

export interface ArcheryParamDecodeResult extends ArcheryConnectionParams {
  warning: string | null;
}

export interface ArcheryConnectionFields extends ArcheryConnectionParams {
  host: string;
  user: string;
}

export interface ArcheryFieldValidation {
  field: "host" | "user" | "instanceName" | "queryLimit" | null;
  message: string;
}

export const ARCHERY_DEFAULT_QUERY_LIMIT = 1000;

/** Decode the only Archery-specific options supported by the connector. */
export function decodeArcheryParams(raw: string): ArcheryParamDecodeResult {
  const result: ArcheryParamDecodeResult = {
    instanceName: "",
    queryLimit: String(ARCHERY_DEFAULT_QUERY_LIMIT),
    warning: null,
  };
  const text = raw.trim();
  if (!text) return result;

  let entries: [string, unknown][];
  if (text.startsWith("{")) {
    try {
      const value: unknown = JSON.parse(text);
      if (!value || typeof value !== "object" || Array.isArray(value)) throw new Error("not an object");
      entries = Object.entries(value as Record<string, unknown>);
    } catch {
      result.warning = "已有 Archery 参数无法解析；请重新填写实例名称和查询行数。";
      result.instanceName = "";
      result.queryLimit = "";
      return result;
    }
  } else {
    entries = [];
    for (const part of text.split(/[;&]/)) {
      if (!part.trim()) continue;
      const separator = part.indexOf("=");
      if (separator < 0) {
        result.warning = "已有 Archery 参数格式无效；请重新填写实例名称和查询行数。";
        result.instanceName = "";
        result.queryLimit = "";
        return result;
      }
      entries.push([part.slice(0, separator).trim(), part.slice(separator + 1).trim()]);
    }
  }

  const seen = new Set<string>();
  for (const [rawKey, value] of entries) {
    const key = rawKey.toLowerCase();
    if (seen.has(key)) {
      result.warning = "已有 Archery 参数重复；请重新填写实例名称和查询行数。";
      result.instanceName = "";
      result.queryLimit = "";
      return result;
    }
    seen.add(key);
    if (key === "instance_name" && typeof value === "string") result.instanceName = value;
    else if (key === "query_limit" && (typeof value === "string" || typeof value === "number")) result.queryLimit = String(value);
    else result.warning = "Archery 仅支持实例名称和查询行数；不支持的旧参数不会保存。";
  }
  return result;
}

/** Emit a canonical JSON object; credentials never belong in Archery params. */
export function encodeArcheryParams(params: ArcheryConnectionParams): string {
  return JSON.stringify({
    instance_name: params.instanceName.trim(),
    query_limit: params.queryLimit.trim().toLowerCase() === "max" ? "max" : Number(params.queryLimit),
  });
}

/** Match the server URL policy: HTTPS by default; HTTP only for literal loopback IPs. */
export function validateArcheryUrl(value: string): string | null {
  const raw = value.trim();
  if (/[\u0000-\u001f\u007f-\u009f\\]/.test(raw)) return "平台 URL 不能包含控制字符或反斜线。";
  if (!/^https?:\/\//i.test(raw)) return "请输入完整的平台 HTTPS 根 URL（可带部署前缀）。";
  let url: URL;
  try {
    url = new URL(raw);
  } catch {
    return "请输入完整的平台 HTTPS 根 URL（可带部署前缀）。";
  }
  if (url.protocol !== "https:" && url.protocol !== "http:") {
    return "平台地址必须使用 HTTPS；HTTP 仅允许字面回环 IP。";
  }
  if (!url.hostname || url.username || url.password) {
    return "平台地址必须包含主机名，且不能包含账号或密码。";
  }
  // URL.search/hash can be empty for a trailing '?' or '#', so also inspect the raw URL.
  const authorityStart = raw.indexOf("://") + 3;
  const suffixOffset = raw.slice(authorityStart).search(/[/?#]/);
  const suffix = suffixOffset < 0 ? "" : raw.slice(authorityStart + suffixOffset);
  if (url.search || url.hash || suffix.includes("?") || suffix.includes("#")) {
    return "平台根 URL 不能包含查询参数或片段。";
  }
  if (url.protocol === "http:") {
    const authority = raw.slice(raw.indexOf("://") + 3).split(/[/?#]/, 1)[0];
    const literalLoopback = /^(?:127\.\d{1,3}\.\d{1,3}\.\d{1,3}|\[::1\])(?::\d{1,5})?$/i.test(authority)
      && (/^127\./.test(url.hostname) || url.hostname === "[::1]");
    if (!literalLoopback) return "明文 HTTP 仅允许字面 127.* 或 [::1] 回环地址。";
  }
  return null;
}

export function validateArcheryConnection(fields: ArcheryConnectionFields): ArcheryFieldValidation | null {
  const urlError = validateArcheryUrl(fields.host);
  if (urlError) return { field: "host", message: urlError };
  if (!fields.user.trim()) return { field: "user", message: "请输入 LDAP 账号。" };
  if (!fields.instanceName.trim()) return { field: "instanceName", message: "请输入 Archery 实际实例名称。" };
  if (new TextEncoder().encode(fields.instanceName.trim()).length > 256 || /[\u0000-\u001f\u007f-\u009f]/.test(fields.instanceName)) {
    return { field: "instanceName", message: "实例名称不能含控制字符，且 UTF-8 编码不能超过 256 字节。" };
  }
  if (fields.queryLimit.trim().toLowerCase() === "max") return null;
  if (!/^\d+$/.test(fields.queryLimit.trim())) return { field: "queryLimit", message: "查询行数必须是 1–10000 之间的整数，或 max（平台授权上限）。" };
  const limit = Number(fields.queryLimit);
  if (!Number.isSafeInteger(limit) || limit < 1 || limit > 10000) {
    return { field: "queryLimit", message: "查询行数必须是 1–10000 之间的整数，或 max（平台授权上限）。" };
  }
  return null;
}

//! 本地协议夹具；不代表真实 Archery/LDAP 服务器验收。
use super::*;
use serde_json::json;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

// 只缩短待测请求期限；并行初始化/登录不属于超时场景，避免先在登录阶段失败。
fn use_short_request_timeout(adapter: &mut Archery) {
    adapter.http = Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .timeout(Duration::from_secs(1))
        .build()
        .unwrap();
}

struct Reply {
    path: &'static str,
    status: u16,
    headers: &'static str,
    body: String,
    contains: Vec<&'static str>,
}
fn reply(path: &'static str, body: Value) -> Reply {
    Reply {
        path,
        status: 200,
        headers: "Content-Type: application/json\r\n",
        body: body.to_string(),
        contains: vec![],
    }
}
fn login() -> Vec<Reply> {
    vec![
        Reply { path: "GET /prefix/login/ ", status: 200,
            headers: "Content-Type: text/html\r\nSet-Cookie: csrftoken=initialCSRF; Path=/prefix/; SameSite=Lax\r\n",
            body: "<html>login</html>".into(), contains: vec![] },
        Reply { path: "POST /prefix/authenticate/ ", status: 200,
            headers: "Content-Type: application/json\r\nSet-Cookie: csrftoken=rotatedCSRF; Path=/prefix/\r\nSet-Cookie: sessionid=loggedSession; HttpOnly; Path=/prefix/\r\n",
            body: json!({"status":0,"data":null}).to_string(),
            contains: vec!["x-csrftoken: initialCSRF", "cookie: csrftoken=initialCSRF", "username=ldap-user&password=secret-LDAP", "referer: http://127.0.0.1:"] },
    ]
}

struct Server {
    url: String,
    count: Arc<AtomicUsize>,
    worker: tokio::task::JoinHandle<()>,
}
impl Drop for Server {
    fn drop(&mut self) {
        self.worker.abort();
    }
}
impl Server {
    async fn start(replies: Vec<Reply>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/prefix", listener.local_addr().unwrap());
        let count = Arc::new(AtomicUsize::new(0));
        let sent = count.clone();
        let worker = tokio::spawn(async move {
            for reply in replies {
                let (mut stream, _) =
                    tokio::time::timeout(Duration::from_secs(30), listener.accept())
                        .await
                        .unwrap()
                        .unwrap();
                sent.fetch_add(1, Ordering::SeqCst);
                let mut data = Vec::new();
                loop {
                    let mut buf = [0; 4096];
                    let n = stream.read(&mut buf).await.unwrap();
                    assert!(n > 0);
                    data.extend_from_slice(&buf[..n]);
                    assert!(data.len() < 512 * 1024);
                    if let Some(end) = data.windows(4).position(|b| b == b"\r\n\r\n") {
                        let headers = String::from_utf8_lossy(&data[..end]).to_ascii_lowercase();
                        let length = headers
                            .lines()
                            .find_map(|line| {
                                line.strip_prefix("content-length:")?
                                    .trim()
                                    .parse::<usize>()
                                    .ok()
                            })
                            .unwrap_or(0);
                        if data.len() >= end + 4 + length {
                            break;
                        }
                    }
                }
                let request = String::from_utf8(data).unwrap();
                assert!(
                    request.lines().next().unwrap().contains(reply.path),
                    "unexpected endpoint"
                );
                let lower = request.to_ascii_lowercase();
                let request_line = request.lines().next().unwrap();
                assert!(
                    !request_line.contains("secret-LDAP")
                        && !request_line.contains("loggedSession")
                        && !request_line.contains("CSRF")
                );
                if reply.path.contains("instance_resource") {
                    assert!(!lower.contains("x-csrftoken:"));
                    assert!(!lower.contains("password=") && !lower.contains("username="));
                }
                if reply.path.contains("/query/") {
                    assert!(!lower.contains("is_masking"));
                    assert!(lower.contains("x-csrftoken: rotatedcsrf"));
                    assert!(lower.contains("sessionid=loggedsession"));
                    assert!(!lower.contains("secret-ldap"));
                }
                for expected in reply.contains {
                    assert!(
                        request
                            .to_ascii_lowercase()
                            .contains(&expected.to_ascii_lowercase()),
                        "缺少预期协议字段 {expected}"
                    );
                }
                if reply.status == 0 {
                    tokio::time::sleep(Duration::from_secs(2)).await;
                    continue;
                }
                let response = format!(
                    "HTTP/1.1 {} Test\r\n{}Content-Length: {}\r\nConnection: close\r\n\r\n{}",
                    reply.status,
                    reply.headers,
                    reply.body.len(),
                    reply.body
                );
                // 响应上限测试中客户端会提前关闭读取。
                let _ = stream.write_all(response.as_bytes()).await;
            }
            // 预期请求用尽后继续计数，证明错误/写入/导出没有重试或额外发送。
            loop {
                let (_stream, _) = listener.accept().await.unwrap();
                sent.fetch_add(1, Ordering::SeqCst);
            }
        });
        Self { url, count, worker }
    }
    fn request(&self) -> ConnectionRequest {
        ConnectionRequest {
            kind: crate::models::DbKind::of("archery"),
            host: self.url.clone(),
            port: 443,
            user: "ldap-user".into(),
            password: "secret-LDAP".into(),
            database: "default-db".into(),
            file: String::new(),
            params: "instance_name=approved-instance;query_limit=5".into(),
            // 普通协议断言不使用1秒极限，避免并行TLS客户端初始化负载误报登录失败。
            timeout_secs: 10,
        }
    }
    async fn assert_count(&self, expected: usize) {
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert!(!self.worker.is_finished(), "模拟服务端协议断言失败");
        assert_eq!(self.count.load(Ordering::SeqCst), expected);
    }
}

const SUPPORTED_QUERIES: &[&str] = &[
    "SELECT TOP (5) [id], [显示名称] FROM [sales].[Order.Items] ORDER BY [id]",
    "SELECT N'中文' FROM [dbo].[users]",
    "SELECT * FROM t LIMIT 1 OFFSET 1",
    "SELECT * FROM t LIMIT 1,2",
    "SELECT * FROM t OFFSET 0",
    "SELECT 1",
    "SELECT '中文;DROP', NULL, TRUE",
    "/* comment */ SELECT * FROM users;",
    "SELECT id, name FROM users WHERE active = TRUE AND (age >= 18 OR age IS NULL) ORDER BY id DESC LIMIT 5",
    "SELECT DISTINCT u.* FROM users u INNER JOIN roles r ON u.role_id = r.id WHERE LOWER(r.name) LIKE 'ops%' ORDER BY u.id LIMIT 5",
    "SELECT o.team_id, COUNT(*), COUNT(DISTINCT o.user_id), SUM(o.amount), MIN(o.amount), MAX(o.amount), ROUND(AVG(o.amount), 2) AS mean FROM orders o LEFT JOIN teams t USING (team_id) WHERE o.amount BETWEEN 10 AND 99 AND o.state IN ('paid', 'open') GROUP BY o.team_id HAVING COUNT(*) > 1 ORDER BY mean DESC LIMIT 5",
    "SELECT CASE WHEN id != 0 THEN UPPER(COALESCE(display_name, 'none')) ELSE '-' END AS display FROM users",
];

const REJECTED_QUERIES: &[&str] = &[
    "SELECT TOP 10 PERCENT id FROM t",
    "SELECT TOP (5) WITH TIES id FROM t ORDER BY id",
    "SELECT TOP (1+1) id FROM t",
    "SELECT TOP (@n) id FROM t",
    "SELECT TOP 1 id FROM t LIMIT 5",
    "SELECT * FROM t LIMIT -1",
    "SELECT * FROM t LIMIT 1 OFFSET -1",
    "SELECT * FROM t LIMIT 1.5",
    "SELECT * FROM t LIMIT 1 OFFSET 1+1",
    "SELECT * FROM t LIMIT 1, -2",
    "SELECT * FROM t LIMIT 18446744073709551616",
    "SELECT * FROM t LIMIT 1 OFFSET 18446744073709551616",
    "",
    ";SELECT 1",
    "SELECT 1;;",
    "SELECT 1; SELECT 2",
    "SELECT 1; DELETE FROM t",
    "DELETE FROM t",
    "CREATE TABLE t(a int)",
    "CALL p()",
    "DO $$BEGIN END$$",
    "EXPLAIN ANALYZE SELECT 1",
    "SELECT 1 INTO OUTFILE '/tmp/x'",
    "SELECT * INTO t FROM s",
    "WITH x AS (DELETE FROM t RETURNING *) SELECT * FROM x",
    "WITH x AS (SELECT 1) SELECT * FROM x",
    "SELECT * FROM t FOR UPDATE",
    "SELECT * FROM t FOR SHARE",
    "SELECT * FROM t LOCK IN SHARE MODE",
    "SELECT * FROM t LIMIT ALL",
    "SELECT * FROM t LIMIT 1 BY id",
    "SELECT * FROM t LIMIT 1 + 2",
    "SELECT 1 LIMIT (SELECT 1)",
    "SELECT @x:=1",
    "SELECT @x",
    "SELECT @@version",
    "SELECT nextval('seq')",
    "SELECT pg_sleep(1)",
    "SELECT GET_LOCK('x', 1)",
    "SELECT schema.count(1)",
    "SELECT \"count\"(1)",
    "SELECT LOWER()",
    "SELECT ROUND(1, 2, 3)",
    "SELECT LOWER(DISTINCT name) FROM t",
    "SELECT lower(unknown_udf())",
    "SELECT * FROM generate_series(1, 2)",
    "SELECT * FROM t WHERE f()=1",
    "SELECT * FROM t JOIN u ON f(t.id) = u.id",
    "SELECT * FROM t ORDER BY f()",
    "SELECT COUNT(*) FROM t GROUP BY f()",
    "SELECT COUNT(*) FROM t HAVING f() = 1",
    "SELECT COUNT(*) OVER () FROM t",
    "SELECT * FROM t WHERE id IN (SELECT id FROM s)",
    "SELECT * FROM (SELECT 1) q",
    "SELECT 1 UNION SELECT 2",
    "/*! DELETE FROM t */ SELECT 1",
    "/*M! DELETE FROM t */ SELECT 1",
    "SELECT /*+ SET_VAR(sort_buffer_size=100) */ 1",
    "SELECT 1 /* outer /* inner */ end */",
    "SELECT * FROM t USE INDEX (idx)",
    "SELECT * FROM t WITH (NOLOCK)",
    "SELECT * FROM t; COMMIT",
    "PRAGMA writable_schema=ON",
    "SELECT 1 \\gexec",
    "SELECT 'x\\';DELETE FROM t;--'",
    "SELECT 1 /* unterminated",
];

#[test]
fn archery_sql_gate_admits_common_queries_and_rejects_unproved_syntax() {
    for sql in SUPPORTED_QUERIES {
        validate_sql(sql).unwrap_or_else(|error| panic!("应允许 {sql}: {error}"));
    }
    for sql in REJECTED_QUERIES {
        let error = validate_sql(sql).expect_err(sql);
        assert_eq!(
            error.downcast_ref::<crate::error::AppError>().unwrap().code,
            "ARCHERY_READ_ONLY",
            "{sql}"
        );
    }
    assert!(validate_sql(&format!("SELECT {}1", "1+".repeat(600))).is_err());
}

#[tokio::test]
async fn archery_common_selects_are_sent_once_using_official_query_contract() {
    let mut replies = login();
    for _ in SUPPORTED_QUERIES {
        replies.push(reply(
            "POST /prefix/query/ ",
            json!({"status":0,"data":{"column_list":["x"],"rows":[[1]]}}),
        ));
    }
    let server = Server::start(replies).await;
    let adapter = Archery::connect(&server.request()).await.unwrap();
    for sql in SUPPORTED_QUERIES {
        assert_eq!(adapter.run("db", "", sql).await.unwrap().rows.len(), 1);
    }
    server.assert_count(2 + SUPPORTED_QUERIES.len()).await;
}

#[tokio::test]
async fn archery_resource_get_expiry_clears_session_without_fallback_or_replay() {
    for mode in ["401", "redirect", "html"] {
        let mut replies = login();
        let mut r = reply("GET /prefix/instance/instance_resource/?", Value::Null);
        match mode {
            "401" => r.status = 401,
            "redirect" => {
                r.status = 302;
                r.headers = "Location: https://untrusted.invalid/\r\n";
            }
            _ => {
                r.headers = "Content-Type: text/html\r\n";
                r.body = "<html>login secret-LDAP</html>".into();
            }
        }
        replies.push(r);
        let server = Server::start(replies).await;
        let adapter = Archery::connect(&server.request()).await.unwrap();
        let error = adapter.containers().await.unwrap_err();
        assert_eq!(
            error.downcast_ref::<crate::error::AppError>().unwrap().code,
            "ARCHERY_SESSION_EXPIRED"
        );
        assert!(!error.to_string().contains("secret-LDAP"));
        assert!(adapter.objects("db").await.is_err());
        assert!(adapter.run("db", "", "SELECT 1").await.is_err());
        server.assert_count(3).await;
    }
}

#[tokio::test]
async fn archery_resource_rows_reject_malformed_shapes_without_data_queries() {
    for data in [
        json!([["a", "b"]]),
        json!([[null]]),
        json!([[]]),
        json!([""]),
        json!({"rows":[["db"]]}),
    ] {
        let mut replies = login();
        replies.push(reply(
            "GET /prefix/instance/instance_resource/?",
            json!({"status":0,"data":data}),
        ));
        let server = Server::start(replies).await;
        let adapter = Archery::connect(&server.request()).await.unwrap();
        let error = adapter.containers().await.unwrap_err();
        assert_eq!(
            error.downcast_ref::<crate::error::AppError>().unwrap().code,
            "ARCHERY_RESPONSE"
        );
        server.assert_count(3).await;
    }
}

#[tokio::test]
async fn archery_session_csrf_catalog_columns_rows_and_null_are_preserved() {
    let mut replies = login();
    let mut databases = reply(
        "GET /prefix/instance/instance_resource/?",
        json!({"status":0,"data":[["db-one"],["db-two"]]}),
    );
    databases.contains = vec![
        "cookie: csrftoken=rotatedCSRF; sessionid=loggedSession",
        "resource_type=database",
        "instance_name=approved-instance",
    ];
    replies.push(databases);
    replies.push(reply(
        "GET /prefix/group/user_all_instances/",
        json!({"status":0,"data":[{"instance_name":"approved-instance","db_type":"mysql"}]}),
    ));
    replies.push(reply(
        "GET /prefix/instance/instance_resource/?",
        json!({"status":0,"data":["users"]}),
    ));
    let mut rows = reply(
        "POST /prefix/query/ ",
        json!({"status":0,"data":{"column_list":["n","empty","null","masked"],"rows":[[9007199254740993u64,"",null,"***"]]}}),
    );
    rows.contains = vec![
        "db_name=db-two",
        "instance_name=approved-instance",
        "limit_num=5",
        "sql_content=SELECT",
    ];
    replies.push(rows);
    let server = Server::start(replies).await;
    let adapter = Archery::connect(&server.request()).await.unwrap();
    assert_eq!(adapter.containers().await.unwrap().len(), 2);
    assert_eq!(adapter.objects("db-two").await.unwrap(), ["users"]);
    let rows = adapter
        .run("db-two", "", "SELECT * FROM users LIMIT 5")
        .await
        .unwrap();
    assert_eq!(rows.columns, ["n", "empty", "null", "masked"]);
    assert_eq!(
        rows.rows,
        vec![vec![
            Some("9007199254740993".into()),
            Some("".into()),
            None,
            Some("***".into())
        ]]
    );
    server.assert_count(6).await;
}

#[tokio::test]
async fn archery_writes_mutations_browse_and_export_send_zero_requests() {
    let server = Server::start(login()).await;
    let adapter = Archery::connect(&server.request()).await.unwrap();
    *adapter.instance_kind.lock().await = Some("mysql".into());
    for sql in REJECTED_QUERIES {
        let error = adapter.run("db", "", sql).await.expect_err(sql);
        assert_eq!(
            error.downcast_ref::<crate::error::AppError>().unwrap().code,
            "ARCHERY_READ_ONLY"
        );
    }
    let schema = adapter.table_columns("db", "users").await.unwrap_err();
    assert_eq!(
        schema
            .downcast_ref::<crate::error::AppError>()
            .unwrap()
            .code,
        "ARCHERY_SCHEMA_UNSUPPORTED"
    );
    assert!(adapter.rows("db", "users", 0, 5).await.is_err());
    assert_eq!(
        adapter
            .export_page("db", "users", None, 0)
            .await
            .err()
            .unwrap()
            .downcast_ref::<crate::error::AppError>()
            .unwrap()
            .code,
        "ARCHERY_EXPORT_UNSUPPORTED"
    );
    assert!(adapter
        .export_page("db", "users", Some("5"), 5)
        .await
        .is_err());
    assert!(adapter.relational_capabilities().await.is_err());
    assert!(adapter.run_sql_batch("db", "SELECT 1").await.is_err());
    server.assert_count(2).await;
}

#[tokio::test]
async fn archery_401_redirect_and_html_expire_session_without_sql_replay() {
    for mode in ["401", "redirect", "html"] {
        let mut replies = login();
        let mut response = reply(
            "POST /prefix/query/ ",
            json!({"status":1,"msg":"secret-LDAP"}),
        );
        match mode {
            "401" => response.status = 401,
            "redirect" => {
                response.status = 302;
                response.headers = "Location: https://untrusted.invalid/\r\n";
            }
            _ => {
                response.headers = "Content-Type: text/html\r\n";
                response.body = "<html>login secret-LDAP</html>".into();
            }
        }
        replies.push(response);
        let server = Server::start(replies).await;
        let adapter = Archery::connect(&server.request()).await.unwrap();
        let error = adapter.run("db", "", "SELECT 1").await.unwrap_err();
        assert_eq!(
            error.downcast_ref::<crate::error::AppError>().unwrap().code,
            "ARCHERY_SESSION_EXPIRED"
        );
        assert!(!format!("{error:#}").contains("secret-LDAP"));
        assert!(adapter.run("db", "", "SELECT 1").await.is_err());
        server.assert_count(3).await;
    }
}

#[tokio::test]
async fn archery_auth_and_permission_errors_hide_server_echoes() {
    let mut replies = login();
    replies[1].body = json!({"status":1,"msg":"secret-LDAP ldap-user session-token"}).to_string();
    let server = Server::start(replies).await;
    let error = Archery::connect(&server.request()).await.err().unwrap();
    assert_eq!(
        error.downcast_ref::<crate::error::AppError>().unwrap().code,
        "ARCHERY_AUTH"
    );
    assert!(!format!("{error:#}").contains("secret-LDAP"));
    server.assert_count(2).await;
    for status in [200, 403] {
        let mut replies = login();
        let mut denied = reply(
            "POST /prefix/query/ ",
            json!({"status":1,"msg":"secret-LDAP permission denied"}),
        );
        denied.status = status;
        replies.push(denied);
        let server = Server::start(replies).await;
        let adapter = Archery::connect(&server.request()).await.unwrap();
        let error = adapter.run("db", "", "SELECT 1").await.unwrap_err();
        assert!(!format!("{error:#}").contains("secret-LDAP"));
        server.assert_count(3).await;
    }
}

#[tokio::test]
async fn archery_missing_csrf_and_incomplete_two_factor_sessions_fail_closed() {
    let mut no_csrf = login();
    no_csrf[0].headers = "Content-Type: text/html\r\n";
    no_csrf.truncate(1);
    let server = Server::start(no_csrf).await;
    let error = Archery::connect(&server.request()).await.err().unwrap();
    assert_eq!(
        error.downcast_ref::<crate::error::AppError>().unwrap().code,
        "ARCHERY_CSRF"
    );
    server.assert_count(1).await;
    let mut two_factor = login();
    two_factor[1].body = json!({"status":0,"data":"temporary-two-factor-session"}).to_string();
    let server = Server::start(two_factor).await;
    let error = Archery::connect(&server.request()).await.err().unwrap();
    assert_eq!(
        error.downcast_ref::<crate::error::AppError>().unwrap().code,
        "ARCHERY_AUTH_UNSUPPORTED"
    );
    assert!(!format!("{error:#}").contains("temporary-two-factor-session"));
    server.assert_count(2).await;
}

#[tokio::test]
async fn archery_deleted_session_cookie_expires_without_sql_replay() {
    let mut replies = login();
    let mut r = reply(
        "POST /prefix/query/ ",
        json!({"status":0,"data":{"column_list":["x"],"rows":[[1]]}}),
    );
    r.headers =
        "Content-Type: application/json\r\nSet-Cookie: sessionid=; Max-Age=0; Path=/prefix/\r\n";
    replies.push(r);
    let server = Server::start(replies).await;
    let adapter = Archery::connect(&server.request()).await.unwrap();
    let error = adapter.run("db", "", "SELECT 1").await.unwrap_err();
    assert_eq!(
        error.downcast_ref::<crate::error::AppError>().unwrap().code,
        "ARCHERY_SESSION_EXPIRED"
    );
    assert!(adapter.run("db", "", "SELECT 1").await.is_err());
    server.assert_count(3).await;
}

#[tokio::test]
async fn archery_missing_auth_data_or_new_session_cookie_cannot_query() {
    for mode in ["no-data", "no-session", "old-session"] {
        let mut replies = login();
        if mode == "no-data" {
            replies[1].body = json!({"status":0}).to_string();
        } else {
            replies[1].headers = "Content-Type: application/json\r\nSet-Cookie: csrftoken=rotatedCSRF; Path=/prefix/\r\n";
        }
        if mode == "old-session" {
            replies[0].headers = "Content-Type: text/html\r\nSet-Cookie: csrftoken=initialCSRF; Path=/prefix/\r\nSet-Cookie: sessionid=oldSession; Path=/prefix/\r\n";
        }
        let server = Server::start(replies).await;
        let error = Archery::connect(&server.request()).await.err().unwrap();
        assert_eq!(
            error.downcast_ref::<crate::error::AppError>().unwrap().code,
            "ARCHERY_AUTH_UNSUPPORTED"
        );
        server.assert_count(2).await;
    }
}

#[tokio::test]
async fn archery_options_enforce_literal_loopback_and_instance_byte_bounds() {
    let server = Server::start(vec![]).await;
    for host in [
        "http://127.0.0.1",
        "http://127.2.3.4:8080/prefix",
        "http://[::1]:8080/prefix",
        "https://archery.example/prefix",
    ] {
        let mut req = server.request();
        req.host = host.into();
        assert!(Archery::options(&req).is_ok(), "{host}");
    }
    for instance in ["x\nsecret".to_string(), "中".repeat(86), "x".repeat(257)] {
        let mut req = server.request();
        req.params = format!("instance_name={instance}");
        assert!(Archery::options(&req).is_err());
    }
    let mut req = server.request();
    req.params = format!("instance_name={}", "x".repeat(256));
    assert!(Archery::options(&req).is_ok());
    server.assert_count(0).await;
}

#[tokio::test]
async fn archery_timeout_is_not_retried_and_requires_reconnection() {
    let mut replies = login();
    let mut slow = reply("POST /prefix/query/ ", Value::Null);
    slow.status = 0;
    replies.push(slow);
    let server = Server::start(replies).await;
    let mut adapter = Archery::connect(&server.request()).await.unwrap();
    use_short_request_timeout(&mut adapter);
    let error = adapter.run("db", "", "SELECT 1").await.unwrap_err();
    assert_eq!(
        error.downcast_ref::<crate::error::AppError>().unwrap().code,
        "ARCHERY_NETWORK"
    );
    assert!(adapter.run("db", "", "SELECT 1").await.is_err());
    server.assert_count(3).await;
}

#[tokio::test]
async fn archery_config_cannot_downgrade_tls_or_replace_endpoints() {
    let server = Server::start(vec![]).await;
    for host in [
        "http://example.org",
        "http://localhost",
        "http://127.1",
        "http://2130706433",
        "http://0x7f000001",
        "http://0177.0.0.1",
        "http://127.000.0.1",
        "http://[0:0:0:0:0:0:0:1]",
        "http://[::ffff:127.0.0.1]",
        "https://user:secret@example.org",
        "https://example.org/?token=secret",
        "https://example.org/#secret",
        "127.0.0.1",
    ] {
        let mut req = server.request();
        req.host = host.into();
        assert!(Archery::connect(&req).await.is_err());
    }
    for params in [
        "instance_name=x;ssl_verify=false",
        "instance_name=x;url=https://evil.invalid",
        "instance_name=x;password=secret",
        "instance_name=x;instance_name=y",
        "query_limit=1",
        "instance_name=x;query_limit=0",
        "@navkit-driver:secret",
    ] {
        let mut req = server.request();
        req.params = params.into();
        assert!(Archery::connect(&req).await.is_err());
    }
    server.assert_count(0).await;
}

#[tokio::test]
async fn archery_response_limits_and_shape_errors_are_explicit() {
    for body in [
        json!({"status":0,"data":{"column_list":["x"],"rows":[[1],[2],[3],[4],[5],[6]]}})
            .to_string(),
        json!({"status":0,"data":{"column_list":["x"],"rows":[[1,2]]}}).to_string(),
        "x".repeat(MAX_RESPONSE_BYTES + 1),
    ] {
        let mut replies = login();
        let mut r = reply("POST /prefix/query/ ", Value::Null);
        r.body = body;
        replies.push(r);
        let server = Server::start(replies).await;
        let adapter = Archery::connect(&server.request()).await.unwrap();
        assert!(adapter.run("db", "", "SELECT 1").await.is_err());
        server.assert_count(3).await;
    }
}

#[tokio::test]
async fn archery_http_facade_uses_shared_session_for_database_switch_and_rejects_batches() {
    let mut replies = login();
    replies.push(reply(
        "GET /prefix/instance/instance_resource/?",
        json!({"status":0,"data":["db-two"]}),
    ));
    let mut query = reply(
        "POST /prefix/query/ ",
        json!({"status":0,"data":{"column_list":["value"],"rows":[[null]]}}),
    );
    query.contains = vec!["db_name=db-two"];
    replies.push(query);
    replies.push(reply(
        "GET /prefix/group/user_all_instances/",
        json!({"status":0,"data":[]}),
    ));
    let server = Server::start(replies).await;
    let req = server.request();
    let http = crate::http_db::HttpDb::connect(req.kind.clone(), &req)
        .await
        .unwrap();
    assert_eq!(http.database, "default-db");
    assert!(http.shares_session_namespace());
    let scoped = http.with_namespace("db-two");
    let registry = crate::db::DbRegistry::default();
    registry
        .write()
        .insert("conn@db-two".into(), Arc::new(crate::db::Db::Http(scoped)));
    let result = crate::db::execute(&registry, "conn@db-two", "SELECT NULL", req.kind.clone())
        .await
        .unwrap();
    assert_eq!(result.sets[0].rows, vec![vec![None]]);
    assert!(
        crate::db::execute(&registry, "conn@db-two", "SELECT 1;DELETE FROM t", req.kind)
            .await
            .is_err()
    );
    assert!(http.rows("db-two", "users", 0, 0).await.is_err());
    assert!(http.table_columns("db-two", "users").await.is_err());
    assert!(http.export_page("db-two", "users", None, 0).await.is_err());
    server.assert_count(5).await;
}

#[test]
fn archery_storage_forces_read_only_on_save_and_tampered_load() {
    let root = std::env::temp_dir().join(format!("navkit-archery-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&root).unwrap();
    let config = crate::models::ConnectionConfig {
        id: "archery-test".into(),
        name: "query-only".into(),
        kind: crate::models::DbKind::of("archery"),
        host: "https://archery.invalid".into(),
        port: 443,
        user: "ldap-user".into(),
        password: String::new(),
        database: String::new(),
        file: String::new(),
        params: "instance_name=approved-instance".into(),
        group: String::new(),
        read_only: false,
        keep_alive: false,
    };
    let store = crate::storage::Store::empty_at(&root);
    store
        .save_connections(vec![config.clone()], vec![])
        .unwrap();
    assert!(store.connections()[0].read_only);
    let mut disk: Value =
        serde_json::from_slice(&std::fs::read(root.join("connections.json")).unwrap()).unwrap();
    assert_eq!(disk["connections"][0]["read_only"], true);
    let mut invalid = config.clone();
    invalid.params.push_str(";password=secret-LDAP");
    assert!(store.save_connections(vec![invalid], vec![]).is_err());
    assert!(
        !String::from_utf8(std::fs::read(root.join("connections.json")).unwrap())
            .unwrap()
            .contains("secret-LDAP")
    );
    disk["connections"][0]["read_only"] = Value::Bool(false);
    std::fs::write(
        root.join("connections.json"),
        serde_json::to_vec(&disk).unwrap(),
    )
    .unwrap();
    let loaded = crate::storage::Store::load_at(&root);
    assert!(loaded.connections()[0].read_only);
    let caps = crate::execution::capabilities(None, &config.kind, false, false);
    assert!(caps.read_only);
    assert_eq!(caps.manual_transaction.level, "unsupported");
    assert_eq!(caps.safe_browse.level, "unsupported");
    // 仅清理本测试在系统临时目录创建的唯一目录。
    assert!(root.parent() == Some(std::env::temp_dir().as_path()));
    assert!(root
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("navkit-archery-"));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn archery_page_preserves_user_bounds_and_detects_overflow() {
    for sql in [
        "SELECT id FROM t ORDER BY id LIMIT 12 OFFSET 7",
        "SELECT id FROM t ORDER BY id LIMIT 7,12",
    ] {
        let plan = pagination::plan(sql, 10, 10, 5).unwrap();
        assert_eq!(plan.limit, Some(2));
        assert_eq!(
            plan.sql.as_deref(),
            Some("SELECT id FROM t ORDER BY id LIMIT 2 OFFSET 17")
        );
        assert!(!plan.empty);
        let empty = pagination::plan(sql, 10, 12, 5).unwrap();
        assert!(empty.empty && empty.sql.is_none());
        assert_eq!(empty.limit, Some(5));
        assert!(pagination::plan(sql, 10, u64::MAX, 5).unwrap().empty);
    }
    let unbounded = pagination::plan("SELECT id FROM t", 20, 100_000, 5).unwrap();
    assert_eq!(
        unbounded.sql.as_deref(),
        Some("SELECT id FROM t LIMIT 5 OFFSET 100000")
    );
    assert!(pagination::plan("SELECT 1 OFFSET 18446744073709551615", 5, 1, 5).is_err());
    assert!(pagination::plan("SELECT 1", 0, 0, 5).is_err());
    let zero = pagination::plan("SELECT id FROM t LIMIT 0", 20, 0, 5).unwrap();
    assert!(!zero.empty);
    assert_eq!(zero.sql.as_deref(), Some("SELECT id FROM t LIMIT 0"));
    assert!(
        pagination::plan("SELECT id FROM t LIMIT 0", 20, 1, 5)
            .unwrap()
            .empty
    );
}

#[tokio::test]
async fn archery_page_detection_is_exact_and_cached_without_guessing() {
    for (data, expected) in [
        (
            json!([{"instance_name":"approved-instance","db_type":"mysql"}]),
            "page",
        ),
        (
            json!([{"instance_name":"approved-instance","db_type":"pgsql"}]),
            "page",
        ),
        (
            json!([{"instance_name":"approved-instance","db_type":"postgresql"}]),
            "page",
        ),
        (
            json!([{"instance_name":"approved-instance","db_type":"clickhouse"}]),
            "page",
        ),
        (
            json!([{"instance_name":"approved-instance","db_type":"oracle"}]),
            "unsupported",
        ),
        (
            json!([{"instance_name":"approved-instance"}]),
            "unsupported",
        ),
        (
            json!([{"instance_name":"other","db_type":"mysql"}]),
            "unsupported",
        ),
        (
            json!([{"instance_name":"approved-instance","db_type":"mysql"},{"instance_name":"approved-instance","db_type":"mysql"}]),
            "unsupported",
        ),
        (json!({"rows":[]}), "unsupported"),
    ] {
        let mut replies = login();
        let mut instance = reply(
            "GET /prefix/group/user_all_instances/?",
            json!({"status":0,"data":data}),
        );
        instance.contains = vec!["cookie: csrftoken=rotatedCSRF; sessionid=loggedSession"];
        replies.push(instance);
        let server = Server::start(replies).await;
        let adapter = Archery::connect(&server.request()).await.unwrap();
        for offset in [0, 5] {
            let plan = adapter
                .plan_query_page("SELECT id FROM t", 20, offset)
                .await
                .unwrap()
                .unwrap();
            assert_eq!(plan.mode, expected);
            if expected == "page" {
                assert_eq!(plan.limit, Some(5));
            }
        }
        server.assert_count(3).await;
    }
}

#[tokio::test]
async fn archery_page_probe_errors_do_not_relogin_retry_or_fallback() {
    for mode in ["401", "redirect", "html", "timeout", "403", "denied"] {
        let mut replies = login();
        let mut r = reply(
            "GET /prefix/group/user_all_instances/?",
            json!({"status":1,"msg":"secret-LDAP"}),
        );
        match mode {
            "401" => r.status = 401,
            "redirect" => {
                r.status = 302;
                r.headers = "Location: https://untrusted.invalid/\r\n";
            }
            "html" => {
                r.headers = "Content-Type: text/html\r\n";
                r.body = "<html>login</html>".into();
            }
            "timeout" => r.status = 0,
            "403" => r.status = 403,
            _ => {}
        }
        replies.push(r);
        let server = Server::start(replies).await;
        let mut adapter = Archery::connect(&server.request()).await.unwrap();
        if mode == "timeout" {
            use_short_request_timeout(&mut adapter);
        }
        let result = adapter.plan_query_page("SELECT 1", 5, 0).await;
        if matches!(mode, "403" | "denied") {
            assert_eq!(result.unwrap().unwrap().mode, "unsupported");
            assert_eq!(
                adapter
                    .plan_query_page("SELECT 1", 5, 5)
                    .await
                    .unwrap()
                    .unwrap()
                    .mode,
                "unsupported"
            );
        } else {
            let error = result.unwrap_err();
            let code = &error.downcast_ref::<crate::error::AppError>().unwrap().code;
            assert_eq!(
                code,
                if mode == "timeout" {
                    "ARCHERY_NETWORK"
                } else {
                    "ARCHERY_SESSION_EXPIRED"
                }
            );
            assert!(adapter.plan_query_page("SELECT 1", 5, 5).await.is_err());
            assert!(adapter.run("db", "", "SELECT 1").await.is_err());
        }
        server.assert_count(3).await;
    }
}

#[tokio::test]
async fn archery_page_execution_uses_shared_session_namespace_and_actual_limit() {
    let mut replies = login();
    replies.push(reply(
        "GET /prefix/instance/instance_resource/?",
        json!({"status":0,"data":["db-two"]}),
    ));
    replies.push(reply(
        "GET /prefix/group/user_all_instances/?",
        json!({"status":0,"data":[{"instance_name":"approved-instance","db_type":"mysql"}]}),
    ));
    let mut query = reply(
        "POST /prefix/query/ ",
        json!({"status":0,"data":{"column_list":["id"],"rows":[[1],[2]]}}),
    );
    query.contains = vec![
        "db_name=db-two",
        "limit_num=2",
        "sql_content=SELECT+id+FROM+t+LIMIT+2+OFFSET+17",
    ];
    replies.push(query);
    let server = Server::start(replies).await;
    let req = server.request();
    let http = crate::http_db::HttpDb::connect(req.kind.clone(), &req)
        .await
        .unwrap();
    let scoped = http.with_namespace("db-two");
    let plan = scoped
        .plan_query_page("SELECT id FROM t LIMIT 12 OFFSET 7", 20, 10)
        .await
        .unwrap()
        .unwrap();
    let registry = crate::db::DbRegistry::default();
    registry
        .write()
        .insert("page".into(), Arc::new(crate::db::Db::Http(scoped)));
    let result = crate::db::execute(&registry, "page", plan.sql.as_ref().unwrap(), req.kind)
        .await
        .unwrap();
    assert_eq!(result.sets[0].rows.len(), 2);
    assert!(
        http.plan_query_page("SELECT id FROM t LIMIT 12 OFFSET 7", 20, 12)
            .await
            .unwrap()
            .unwrap()
            .empty
    );
    server.assert_count(5).await;
}

#[tokio::test]
async fn archery_user_limit_controls_request_and_response_bound_including_zero() {
    for (sql, limit, rows, expected_ok) in [
        ("SELECT 1 LIMIT 2", "limit_num=2", json!([[1], [2]]), true),
        (
            "SELECT 1 LIMIT 7,2",
            "limit_num=2",
            json!([[1], [2], [3]]),
            false,
        ),
        ("SELECT 1 LIMIT 0", "limit_num=0", json!([]), true),
        ("SELECT 1 LIMIT 0", "limit_num=0", json!([[1]]), false),
        ("SELECT 1 LIMIT 100", "limit_num=5", json!([[1]]), true),
    ] {
        let mut replies = login();
        let mut query = reply(
            "POST /prefix/query/ ",
            json!({"status":0,"data":{"column_list":["id"],"rows":rows}}),
        );
        query.contains = vec![limit];
        replies.push(query);
        let server = Server::start(replies).await;
        let adapter = Archery::connect(&server.request()).await.unwrap();
        assert_eq!(adapter.run("db", "", sql).await.is_ok(), expected_ok);
        server.assert_count(3).await;
    }
}

#[tokio::test]
async fn archery_max_is_original_single_query_and_accepts_platform_budget_above_ten_thousand() {
    let mut replies = login();
    replies.push(reply(
        "GET /prefix/group/user_all_instances/",
        json!({"status":0,"data":[{"instance_name":"approved-instance","db_type":"mysql"}]}),
    ));
    let mut response = reply(
        "POST /prefix/query/ ",
        json!({"status":0,"data":{"column_list":["id"],"rows":(0..15000).map(|n| vec![n]).collect::<Vec<_>>()}}),
    );
    response.contains = vec!["limit_num=0", "sql_content=SELECT+id+FROM+dbo.users"];
    replies.push(response);
    let server = Server::start(replies).await;
    let mut request = server.request();
    request.params = "instance_name=approved-instance;query_limit=max".into();
    let adapter = Archery::connect(&request).await.unwrap();
    let plan = adapter
        .plan_query_page("SELECT id FROM dbo.users", 200, 0)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(plan.mode, "single");
    assert!(plan.sql.is_none());
    assert_eq!(
        adapter
            .run("db", "", "SELECT id FROM dbo.users")
            .await
            .unwrap()
            .rows
            .len(),
        15000
    );
    server.assert_count(4).await;
}

#[tokio::test]
async fn archery_max_respects_explicit_top_and_limit_including_zero_without_replay() {
    for (sql, rows, ok) in [
        (
            "SELECT TOP (2) [id] FROM [dbo].[users]",
            json!([[1], [2]]),
            true,
        ),
        ("SELECT TOP (0) id FROM dbo.users", json!([]), true),
        ("SELECT 1 LIMIT 0", json!([[1]]), false),
        ("SELECT 1 LIMIT 2", json!([[1], [2], [3]]), false),
    ] {
        let mut replies = login();
        replies.push(reply(
            "GET /prefix/group/user_all_instances/",
            json!({"status":0,"data":[{"instance_name":"approved-instance","db_type":"mysql"}]}),
        ));
        let mut response = reply(
            "POST /prefix/query/ ",
            json!({"status":0,"data":{"column_list":["id"],"rows":rows}}),
        );
        response.contains = vec!["limit_num=0"];
        replies.push(response);
        let server = Server::start(replies).await;
        let mut request = server.request();
        request.params = "instance_name=approved-instance;query_limit=max".into();
        let adapter = Archery::connect(&request).await.unwrap();
        assert_eq!(adapter.run("db", "", sql).await.is_ok(), ok, "{sql}");
        server.assert_count(4).await;
    }
}

fn mssql_kind_reply() -> Reply {
    reply(
        "GET /prefix/group/user_all_instances/",
        json!({"status":0,"data":[{"instance_name":"approved-instance","db_type":"mssql"}]}),
    )
}
fn metadata_reply(columns: &[&str], rows: Value) -> Reply {
    let mut response = reply(
        "POST /prefix/query/ ",
        json!({"status":0,"data":{"column_list":columns,"rows":rows}}),
    );
    response.contains = vec![
        "db_name=SalesDb",
        "limit_num=0",
        "TOP+%282147483647%29",
        "sessionid=loggedSession",
    ];
    response
}
fn metadata_resolve() -> Reply {
    metadata_reply(
        &["schema_name", "table_name", "object_id", "__total"],
        json!([["Sales", "Order.Items", 42, 1]]),
    )
}
fn metadata_columns() -> Reply {
    metadata_reply(
        &[
            "column_id",
            "column_name",
            "type_schema",
            "data_type",
            "is_user_defined",
            "max_length",
            "numeric_precision",
            "numeric_scale",
            "is_nullable",
            "is_identity",
            "identity_seed",
            "identity_increment",
            "collation_name",
            "default_name",
            "default_value",
            "computed_definition",
            "is_persisted",
            "comment",
            "__total",
        ],
        json!([
            [
                1, "ID", "sys", "int", 0, 4, 10, 0, 0, 1, "1", "1", null, null, null, null, null,
                "主键", 2
            ],
            [
                2,
                "名称",
                "sys",
                "nvarchar",
                0,
                80,
                0,
                0,
                1,
                0,
                null,
                null,
                "Chinese_PRC_CI_AS",
                "DF_Name",
                "(N'中文')",
                null,
                null,
                "<script>alert(1)</script>",
                2
            ]
        ]),
    )
}
fn metadata_indexes() -> Reply {
    metadata_reply(
        &[
            "index_id",
            "index_name",
            "index_type",
            "is_unique",
            "is_primary_key",
            "is_unique_constraint",
            "is_disabled",
            "filter_definition",
            "index_column_id",
            "key_ordinal",
            "is_descending_key",
            "is_included_column",
            "column_name",
            "__total",
        ],
        json!([
            [
                1,
                "PK_Items",
                "CLUSTERED",
                1,
                1,
                0,
                0,
                null,
                1,
                1,
                0,
                0,
                "ID",
                3
            ],
            [
                2,
                "IX_Name",
                "NONCLUSTERED",
                0,
                0,
                0,
                0,
                "[名称] IS NOT NULL",
                1,
                1,
                1,
                0,
                "名称",
                3
            ],
            [
                2,
                "IX_Name",
                "NONCLUSTERED",
                0,
                0,
                0,
                0,
                "[名称] IS NOT NULL",
                2,
                0,
                0,
                1,
                "ID",
                3
            ]
        ]),
    )
}
fn metadata_empty_checks() -> Reply {
    metadata_reply(
        &[
            "constraint_name",
            "definition",
            "is_disabled",
            "is_not_trusted",
            "__total",
        ],
        json!([["CK_ID", "([ID]>(0))", 0, 0, 1]]),
    )
}
fn metadata_empty_fks() -> Reply {
    metadata_reply(
        &[
            "constraint_name",
            "constraint_column_id",
            "column_name",
            "ref_schema",
            "ref_table",
            "ref_column",
            "on_delete",
            "on_update",
            "is_disabled",
            "is_not_trusted",
            "__total",
        ],
        json!([[
            "FK_Parent",
            1,
            "ID",
            "dbo",
            "Parent",
            "ID",
            "CASCADE",
            "NO_ACTION",
            0,
            0,
            1
        ]]),
    )
}

#[tokio::test]
async fn archery_mssql_schema_uses_shared_query_session_preserves_defaults_pk_unicode_and_namespace(
) {
    let mut replies = login();
    replies.push(mssql_kind_reply());
    replies.push(metadata_resolve());
    replies.push(metadata_columns());
    replies.push(metadata_indexes());
    replies.push(metadata_empty_checks());
    replies.push(metadata_empty_fks());
    replies.push(metadata_resolve());
    let server = Server::start(replies).await;
    // 连接行数只有5；元数据有独立授权预算，不拿配置最小值截断结构。
    let adapter = Archery::connect(&server.request()).await.unwrap();
    let snapshot = adapter
        .metadata("SalesDb", "[Sales].[Order.Items]")
        .await
        .unwrap();
    assert_eq!(snapshot.schema, "Sales");
    assert_eq!(snapshot.table, "Order.Items");
    assert_eq!(snapshot.columns.len(), 2);
    assert!(snapshot.columns[0].primary_key);
    assert!(snapshot.columns[0].auto_increment);
    assert_eq!(snapshot.columns[1].default.as_deref(), Some("(N'中文')"));
    assert_eq!(snapshot.columns[1].data_type, "[nvarchar](40)");
    assert!(snapshot.ddl.contains("CREATE TABLE [Sales].[Order.Items]"));
    assert!(snapshot.ddl.contains("PRIMARY KEY CLUSTERED ([ID] ASC)"));
    assert!(snapshot.ddl.contains("IDENTITY(1,1)"));
    assert!(snapshot.ddl.contains("CREATE NONCLUSTERED INDEX [IX_Name]"));
    assert!(snapshot
        .ddl
        .contains("([名称] DESC) INCLUDE ([ID]) WHERE [名称] IS NOT NULL"));
    assert!(snapshot.ddl.contains("CONSTRAINT [CK_ID] CHECK ([ID]>(0))"));
    assert!(snapshot.ddl.contains(
        "FOREIGN KEY ([ID]) REFERENCES [dbo].[Parent] ([ID]) ON DELETE CASCADE ON UPDATE NO ACTION"
    ));
    assert!(snapshot
        .ddl
        .contains("CONSTRAINT [DF_Name] DEFAULT (N'中文')"));
    assert!(snapshot.sections[0].sql.contains("N'MS_Description'"));
    assert!(!snapshot.sections[0].columns.iter().any(|c| c == "__total"));
    assert_eq!(snapshot.sections.len(), 4);
    assert!(!snapshot.warnings.is_empty());
    let schema = snapshot.table_schema().unwrap();
    assert_eq!(schema.columns[1].length, Some(40));
    assert_eq!(
        schema.columns[1].comment.as_deref(),
        Some("<script>alert(1)</script>")
    );
    assert!(schema.indexes[0].primary);
    assert_eq!(schema.indexes[0].columns, ["ID"]);
    assert_eq!(schema.indexes[1].columns, ["名称"]);
    assert_eq!(schema.foreign_keys[0].ref_schema.as_deref(), Some("dbo"));
    server.assert_count(9).await;
}

#[tokio::test]
async fn archery_mssql_metadata_rejects_truncation_ambiguity_and_permission_without_fallback() {
    for mode in ["truncated", "ambiguous", "denied", "changed"] {
        let mut replies = login();
        replies.push(mssql_kind_reply());
        match mode {
            "truncated" => replies.push(metadata_reply(
                &["schema_name", "table_name", "object_id", "__total"],
                json!([["dbo", "users", 1, 2]]),
            )),
            "ambiguous" => replies.push(metadata_reply(
                &["schema_name", "table_name", "object_id", "__total"],
                json!([["dbo", "users", 1, 2], ["other", "users", 2, 2]]),
            )),
            "denied" => replies.push(reply(
                "POST /prefix/query/ ",
                json!({"status":2,"msg":"secret-LDAP","data":{}}),
            )),
            _ => {
                replies.push(metadata_resolve());
                replies.push(metadata_columns());
                replies.push(metadata_indexes());
                replies.push(metadata_empty_checks());
                replies.push(metadata_empty_fks());
                replies.push(metadata_reply(
                    &["schema_name", "table_name", "object_id", "__total"],
                    json!([["Sales", "Order.Items", 43, 1]]),
                ));
            }
        }
        let expected = replies.len();
        let server = Server::start(replies).await;
        let adapter = Archery::connect(&server.request()).await.unwrap();
        let error = adapter
            .metadata(
                "SalesDb",
                if mode == "changed" {
                    "[Sales].[Order.Items]"
                } else {
                    "users"
                },
            )
            .await
            .unwrap_err();
        assert!(!error.to_string().contains("secret-LDAP"));
        server.assert_count(expected).await;
    }
}

#[tokio::test]
async fn archery_mssql_table_list_is_schema_qualified_and_single_query_mode_is_explicit() {
    let mut replies = login();
    replies.push(mssql_kind_reply());
    replies.push(metadata_reply(
        &["schema_name", "table_name", "object_id", "__total"],
        json!([["dbo", "users", 1, 2], ["other", "users", 2, 2]]),
    ));
    let server = Server::start(replies).await;
    let adapter = Archery::connect(&server.request()).await.unwrap();
    let plan = adapter
        .plan_query_page("SELECT id FROM dbo.users", 200, 0)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(plan.mode, "single");
    assert_eq!(
        adapter.objects("SalesDb").await.unwrap(),
        ["[dbo].[users]", "[other].[users]"]
    );
    server.assert_count(4).await;
}

#[tokio::test]
async fn archery_mssql_max_normalizes_top_without_lowercasing_sql_literals() {
    let mut replies = login();
    replies.push(mssql_kind_reply());
    let mut query = reply(
        "POST /prefix/query/ ",
        json!({"status":0,"data":{"column_list":["id"],"rows":[[1]]}}),
    );
    query.contains = vec![
        "limit_num=0",
        "sql_content=SELECT+TOP+2147483647",
        "%27MixedCase%27",
    ];
    replies.push(query);
    let server = Server::start(replies).await;
    let mut request = server.request();
    request.params = "instance_name=approved-instance;query_limit=max".into();
    let adapter = Archery::connect(&request).await.unwrap();
    adapter
        .run(
            "SalesDb",
            "",
            "SELECT [ID] FROM [Sales].[Users] WHERE [Name] = 'MixedCase'",
        )
        .await
        .unwrap();
    server.assert_count(4).await;
}

fn completion_reply(rows: Value) -> Reply {
    metadata_reply(
        &[
            "schema_name",
            "table_name",
            "table_comment",
            "column_id",
            "column_name",
            "type_schema",
            "data_type",
            "is_user_defined",
            "max_length",
            "numeric_precision",
            "numeric_scale",
            "comment",
            "__total",
        ],
        rows,
    )
}

#[tokio::test]
async fn archery_completion_reads_columns_once_through_command_http_projection() {
    let mut replies = login();
    replies.push(reply(
        "GET /prefix/instance/instance_resource/?",
        json!({"status":0,"data":["SalesDb"]}),
    ));
    replies.push(mssql_kind_reply());
    let mut response = completion_reply(json!([
        [
            "Sales",
            "Order.Items",
            "订单",
            1,
            "ID",
            "sys",
            "int",
            0,
            4,
            10,
            0,
            "编号",
            4
        ],
        [
            "Sales",
            "Order.Items",
            "订单",
            2,
            "display.name",
            "sys",
            "nvarchar",
            0,
            80,
            0,
            0,
            null,
            4
        ],
        [
            "audit",
            "Order.Items",
            null,
            1,
            "audit_id",
            "sys",
            "bigint",
            0,
            8,
            19,
            0,
            null,
            4
        ],
        [
            "Odd.Schema",
            "Ta]ble",
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            4
        ]
    ]));
    response.contains.extend([
        "db_name=SalesDb",
        "limit_num=0",
        "sql_content=SELECT+TOP+%282147483647%29",
        "sys.columns",
    ]);
    replies.push(response);
    let server = Server::start(replies).await;
    let request = server.request();
    let adapter = Archery::connect(&request).await.unwrap();
    let http = crate::http_db::HttpDb::from_adapter(&request, Box::new(adapter))
        .await
        .unwrap();
    let scoped = crate::db::Db::Http(http.with_namespace("SalesDb"));
    let data = crate::commands::load_completion_data(&scoped, request.kind, "SalesDb")
        .await
        .unwrap();
    assert_eq!(data["__schemas__"], json!(["Odd.Schema", "Sales", "audit"]));
    assert_eq!(data["__meta__"]["dialect"], json!("mssql"));
    assert_eq!(data["[Sales].[Order.Items]"], json!(["ID", "display.name"]));
    assert_eq!(data["[audit].[Order.Items]"], json!(["audit_id"]));
    assert_eq!(
        data["__meta__"]["relations"]["[Sales].[Order.Items]"]["name_parts"],
        json!(["Sales", "Order.Items"])
    );
    assert_eq!(
        data["__meta__"]["relations"]["[Sales].[Order.Items]"]["comment"],
        json!("订单")
    );
    assert_eq!(
        data["__meta__"]["columns"]["[Sales].[Order.Items]"]["display.name"]["type"],
        json!("[nvarchar](40)")
    );
    assert_eq!(
        data["__meta__"]["columns"]["[Sales].[Order.Items]"]["ID"]["comment"],
        json!("编号")
    );
    assert_eq!(
        data["__meta__"]["relations"]["[Odd.Schema].[Ta]]ble]"]["columns_known"],
        json!(false)
    );
    server.assert_count(5).await;
}

#[tokio::test]
async fn archery_completion_rejects_denied_truncated_and_duplicate_metadata_without_fallback() {
    for mode in ["denied", "truncated", "duplicate"] {
        let mut replies = login();
        replies.push(mssql_kind_reply());
        replies.push(match mode {
            "denied" => reply(
                "POST /prefix/query/ ",
                json!({"status":2,"msg":"secret-LDAP","data":{}}),
            ),
            "truncated" => completion_reply(json!([[
                "dbo", "users", null, 1, "ID", "sys", "int", 0, 4, 10, 0, null, 2
            ]])),
            _ => completion_reply(json!([
                ["dbo", "users", null, 1, "ID", "sys", "int", 0, 4, 10, 0, null, 2],
                ["dbo", "users", null, 1, "ID", "sys", "int", 0, 4, 10, 0, null, 2]
            ])),
        });
        let server = Server::start(replies).await;
        let adapter = Archery::connect(&server.request()).await.unwrap();
        let error = adapter
            .archery_completion_data("SalesDb")
            .await
            .unwrap_err();
        assert!(!error.to_string().contains("secret-LDAP"));
        server.assert_count(4).await;
    }
}

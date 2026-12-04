//! Localhost-only HTTP/1.1 hook receiver for Claude Code lifecycle events.
//!
//! Binds strictly to `127.0.0.1:<port>` using Tokio TCP networking with zero
//! additional HTTP framework dependencies. Requires a per-install token,
//! `Content-Type: application/json`, and loopback `Host`, and rejects browser
//! `Origin`/`Sec-Fetch-Site` headers. Always responds immediately with
//! `200 OK` and `{}` on valid events so Claude Code is never blocked.

use crate::domain::claude_code::{ClaudeHookPayload, CLAUDE_CODE_HOOK_PATH};
use crate::models::types::{AppState, EngineEvent};
use crate::services::claude_code_config::hook_endpoint_url;
use log::{debug, info, warn};
use std::sync::Arc;
use tauri::Emitter;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::Sender;
use tokio::sync::{Mutex, Semaphore};
use tokio::time::{timeout, Duration};

const MAX_HEADER_BYTES: usize = 16 * 1024;
const MAX_BODY_BYTES: usize = 256 * 1024;
const MAX_CONCURRENT_CONNECTIONS: usize = 16;
const CONNECTION_TIMEOUT: Duration = Duration::from_secs(2);

struct RunningServer {
    port: u16,
    token: String,
    handle: tokio::task::JoinHandle<()>,
}

/// Manages the lifecycle of the localhost Claude Code HTTP hook listener.
#[derive(Clone, Default)]
pub struct ClaudeServerManager {
    running: Arc<Mutex<Option<RunningServer>>>,
}

impl ClaudeServerManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ensures the listener is running on `(port, token)` when `should_run` is
    /// `true`, or stops it cleanly when `should_run` is `false`.
    pub async fn sync(
        &self,
        should_run: bool,
        port: u16,
        token: String,
        tx: Sender<EngineEvent>,
        app_state: AppState,
    ) {
        let mut guard = self.running.lock().await;
        if !should_run {
            if let Some(prev) = guard.take() {
                prev.handle.abort();
                info!("Stopped Claude Code HTTP hook listener");
            }
            app_state.set_claude_server_status(port, false, None).await;
            let status = app_state.get_claude_code_status().await;
            let _ = app_state
                .app_handle
                .emit("claude-code-status-changed", &status);
            return;
        }

        if let Some(existing) = guard.as_ref() {
            if existing.port == port && existing.token == token && !existing.handle.is_finished() {
                return;
            }
        }

        if let Some(prev) = guard.take() {
            prev.handle.abort();
        }

        let addr = format!("127.0.0.1:{port}");
        match TcpListener::bind(&addr).await {
            Ok(listener) => {
                info!("HTTP hook listener started on {}", hook_endpoint_url(port));
                app_state.set_claude_server_status(port, true, None).await;
                let status = app_state.get_claude_code_status().await;
                let _ = app_state
                    .app_handle
                    .emit("claude-code-status-changed", &status);

                let expected_token = token.clone();
                let handle = tokio::spawn(async move {
                    serve_listener(listener, Some(port), expected_token, tx).await;
                });
                *guard = Some(RunningServer {
                    port,
                    token,
                    handle,
                });
            }
            Err(err) => {
                let msg = format!("Could not listen on {addr}: {err}");
                warn!("{msg}");
                app_state
                    .set_claude_server_status(port, false, Some(msg))
                    .await;
                let status = app_state.get_claude_code_status().await;
                let _ = app_state
                    .app_handle
                    .emit("claude-code-status-changed", &status);
            }
        }
    }

    /// Stops any active listener task.
    pub async fn stop(&self, port: u16, app_state: &AppState) {
        let mut guard = self.running.lock().await;
        if let Some(prev) = guard.take() {
            prev.handle.abort();
            info!("Stopped Claude Code HTTP hook listener");
        }
        app_state.set_claude_server_status(port, false, None).await;
        let status = app_state.get_claude_code_status().await;
        let _ = app_state
            .app_handle
            .emit("claude-code-status-changed", &status);
    }
}

/// Runs the TCP accept loop on an already-bound listener.
pub async fn serve_listener(
    listener: TcpListener,
    expected_port: Option<u16>,
    expected_token: String,
    tx: Sender<EngineEvent>,
) {
    let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_CONNECTIONS));
    let expected_token = Arc::new(expected_token);

    loop {
        match listener.accept().await {
            Ok((mut stream, _peer)) => {
                let Ok(permit) = semaphore.clone().try_acquire_owned() else {
                    let resp = http_json_response(
                        503,
                        "Service Unavailable",
                        r#"{"error":"too many concurrent connections"}"#,
                    );
                    let _ = stream.write_all(&resp).await;
                    let _ = stream.shutdown().await;
                    continue;
                };
                let tx = tx.clone();
                let token = Arc::clone(&expected_token);
                tokio::spawn(async move {
                    let _permit = permit;
                    if let Err(err) = timeout(
                        CONNECTION_TIMEOUT,
                        handle_connection(stream, expected_port, &token, tx),
                    )
                    .await
                    {
                        debug!("Hook HTTP connection timed out: {err}");
                    }
                });
            }
            Err(err) => {
                warn!("Accept error on hook listener: {err}");
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        }
    }
}

async fn handle_connection(
    mut stream: TcpStream,
    expected_port: Option<u16>,
    expected_token: &str,
    tx: Sender<EngineEvent>,
) {
    let response = match read_http_request(&mut stream).await {
        Ok(request) => route_request(&request, expected_port, expected_token, &tx),
        Err(ReadError::HeadersTooLarge) => http_json_response(
            431,
            "Request Header Fields Too Large",
            r#"{"error":"headers too large"}"#,
        ),
        Err(ReadError::PayloadTooLarge) => {
            http_json_response(413, "Payload Too Large", r#"{"error":"payload too large"}"#)
        }
        Err(ReadError::BadRequest) => {
            http_json_response(400, "Bad Request", r#"{"error":"bad request"}"#)
        }
        Err(ReadError::Io) => return,
    };

    let _ = stream.write_all(&response).await;
    let _ = stream.shutdown().await;
}

#[derive(Debug, PartialEq, Eq)]
struct ParsedRequest {
    method: String,
    path: String,
    query: Option<String>,
    content_type: Option<String>,
    host: Option<String>,
    has_browser_fetch_headers: bool,
    body: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
enum ReadError {
    HeadersTooLarge,
    PayloadTooLarge,
    BadRequest,
    Io,
}

#[derive(Debug, PartialEq, Eq)]
struct HeaderBlock {
    method: String,
    path: String,
    query: Option<String>,
    content_length: Option<usize>,
    content_type: Option<String>,
    host: Option<String>,
    has_browser_fetch_headers: bool,
    is_chunked: bool,
    expect_continue: bool,
}

async fn read_http_request(stream: &mut TcpStream) -> Result<ParsedRequest, ReadError> {
    let mut buf = Vec::with_capacity(4096);
    let mut temp = [0u8; 8192];

    let header_end = loop {
        if let Some(pos) = find_header_end(&buf) {
            break pos;
        }
        if buf.len() >= MAX_HEADER_BYTES {
            return Err(ReadError::HeadersTooLarge);
        }
        let n = stream.read(&mut temp).await.map_err(|_| ReadError::Io)?;
        if n == 0 {
            return Err(ReadError::BadRequest);
        }
        buf.extend_from_slice(&temp[..n]);
    };

    let header_bytes = &buf[..header_end];
    let headers = parse_header_block(header_bytes)?;
    let mut remainder = buf[header_end + 4..].to_vec();

    if headers.expect_continue {
        let _ = stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n").await;
    }

    let body = if headers.is_chunked {
        read_chunked_body(stream, &mut remainder).await?
    } else if let Some(len) = headers.content_length {
        if len > MAX_BODY_BYTES {
            return Err(ReadError::PayloadTooLarge);
        }
        remainder.reserve(len.saturating_sub(remainder.len()));
        while remainder.len() < len {
            let n = stream.read(&mut temp).await.map_err(|_| ReadError::Io)?;
            if n == 0 {
                return Err(ReadError::BadRequest);
            }
            remainder.extend_from_slice(&temp[..n]);
        }
        remainder.truncate(len);
        remainder
    } else {
        Vec::new()
    };

    Ok(ParsedRequest {
        method: headers.method,
        path: headers.path,
        query: headers.query,
        content_type: headers.content_type,
        host: headers.host,
        has_browser_fetch_headers: headers.has_browser_fetch_headers,
        body,
    })
}

async fn read_chunked_body<R: AsyncRead + Unpin>(
    reader: &mut R,
    buf: &mut Vec<u8>,
) -> Result<Vec<u8>, ReadError> {
    let mut temp = [0u8; 8192];
    let mut out = Vec::new();
    let mut cursor = 0usize;

    loop {
        match decode_chunked_step(buf, &mut cursor, &mut out) {
            ChunkStep::Complete => return Ok(out),
            ChunkStep::TooLarge => return Err(ReadError::PayloadTooLarge),
            ChunkStep::Malformed => return Err(ReadError::BadRequest),
            ChunkStep::Incomplete => {
                // Drop already-consumed prefix bytes to bound buffer memory to O(N).
                if cursor > 0 {
                    buf.drain(..cursor);
                    cursor = 0;
                }
                if buf.len() > MAX_BODY_BYTES + 64 * 1024 {
                    return Err(ReadError::PayloadTooLarge);
                }
                let n = reader.read(&mut temp).await.map_err(|_| ReadError::Io)?;
                if n == 0 {
                    return Err(ReadError::BadRequest);
                }
                buf.extend_from_slice(&temp[..n]);
            }
        }
    }
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

/// Pure HTTP/1.x request-line + header parser.
fn parse_header_block(raw: &[u8]) -> Result<HeaderBlock, ReadError> {
    let text = std::str::from_utf8(raw).map_err(|_| ReadError::BadRequest)?;
    let mut lines = text.split("\r\n");
    let request_line = lines.next().ok_or(ReadError::BadRequest)?;
    let mut parts = request_line.split_whitespace();
    let method = parts
        .next()
        .ok_or(ReadError::BadRequest)?
        .to_ascii_uppercase();
    let target = parts.next().ok_or(ReadError::BadRequest)?;
    let _version = parts.next().ok_or(ReadError::BadRequest)?;

    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), Some(q.to_string())),
        None => (target.to_string(), None),
    };

    let mut content_length = None;
    let mut content_type = None;
    let mut host = None;
    let mut has_browser_fetch_headers = false;
    let mut is_chunked = false;
    let mut expect_continue = false;

    for line in lines {
        if line.is_empty() {
            continue;
        }
        let Some((name, value)) = line.split_once(':') else {
            return Err(ReadError::BadRequest);
        };
        let name = name.trim().to_ascii_lowercase();
        let value = value.trim();
        match name.as_str() {
            "content-length" => {
                let parsed = value.parse::<usize>().map_err(|_| ReadError::BadRequest)?;
                content_length = Some(parsed);
            }
            "content-type" => {
                content_type = Some(value.to_string());
            }
            "host" => {
                host = Some(value.to_string());
            }
            "origin" | "sec-fetch-site" => {
                has_browser_fetch_headers = true;
            }
            "transfer-encoding" => {
                if value
                    .split(',')
                    .any(|token| token.trim().eq_ignore_ascii_case("chunked"))
                {
                    is_chunked = true;
                }
            }
            "expect" => {
                if value.eq_ignore_ascii_case("100-continue") {
                    expect_continue = true;
                }
            }
            _ => {}
        }
    }

    Ok(HeaderBlock {
        method,
        path,
        query,
        content_length,
        content_type,
        host,
        has_browser_fetch_headers,
        is_chunked,
        expect_continue,
    })
}

#[derive(Debug, PartialEq, Eq)]
enum ChunkStep {
    Complete,
    Incomplete,
    TooLarge,
    Malformed,
}

fn decode_chunked_step(raw: &[u8], cursor: &mut usize, out: &mut Vec<u8>) -> ChunkStep {
    loop {
        let step_start = *cursor;
        let Some(rel_crlf) = raw[step_start..].windows(2).position(|w| w == b"\r\n") else {
            return ChunkStep::Incomplete;
        };
        let size_line = match std::str::from_utf8(&raw[step_start..step_start + rel_crlf]) {
            Ok(s) => s,
            Err(_) => return ChunkStep::Malformed,
        };
        let size_hex = size_line.split(';').next().unwrap_or("").trim();
        let Ok(chunk_len) = usize::from_str_radix(size_hex, 16) else {
            return ChunkStep::Malformed;
        };
        let data_start = step_start + rel_crlf + 2;

        if chunk_len == 0 {
            if raw[data_start..].starts_with(b"\r\n")
                || raw[data_start..].windows(4).any(|w| w == b"\r\n\r\n")
            {
                *cursor = data_start;
                return ChunkStep::Complete;
            }
            return ChunkStep::Incomplete;
        }

        if out.len().saturating_add(chunk_len) > MAX_BODY_BYTES {
            return ChunkStep::TooLarge;
        }

        let Some(needed) = data_start
            .checked_add(chunk_len)
            .and_then(|end| end.checked_add(2))
        else {
            return ChunkStep::TooLarge;
        };
        if raw.len() < needed {
            return ChunkStep::Incomplete;
        }

        out.extend_from_slice(&raw[data_start..data_start + chunk_len]);
        if &raw[data_start + chunk_len..data_start + chunk_len + 2] != b"\r\n" {
            return ChunkStep::Malformed;
        }
        *cursor = needed;
    }
}

#[cfg(test)]
#[derive(Debug, PartialEq, Eq)]
enum ChunkDecode {
    Complete(Vec<u8>),
    Incomplete,
    TooLarge,
    Malformed,
}

#[cfg(test)]
fn decode_chunked_body(raw: &[u8]) -> ChunkDecode {
    let mut out = Vec::new();
    let mut cursor = 0;
    match decode_chunked_step(raw, &mut cursor, &mut out) {
        ChunkStep::Complete => ChunkDecode::Complete(out),
        ChunkStep::Incomplete => ChunkDecode::Incomplete,
        ChunkStep::TooLarge => ChunkDecode::TooLarge,
        ChunkStep::Malformed => ChunkDecode::Malformed,
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter()
        .zip(b.iter())
        .fold(0u8, |acc, (&x, &y)| acc | (x ^ y))
        == 0
}

fn is_loopback_host(host: &str, expected_port: Option<u16>) -> bool {
    let trimmed = host.trim().to_ascii_lowercase();
    if trimmed == "127.0.0.1" || trimmed == "localhost" {
        return true;
    }
    if let Some((name, port_str)) = trimmed.rsplit_once(':') {
        if (name == "127.0.0.1" || name == "localhost") && port_str.parse::<u16>().is_ok() {
            return expected_port.is_none_or(|port| port_str.parse::<u16>().ok() == Some(port));
        }
    }
    false
}

fn is_json_content_type(content_type: Option<&str>) -> bool {
    let Some(ct) = content_type else {
        return false;
    };
    let media_type = ct.split(';').next().unwrap_or("").trim();
    media_type.eq_ignore_ascii_case("application/json")
}

fn query_param<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        if k == key {
            Some(v)
        } else {
            None
        }
    })
}

fn route_request(
    req: &ParsedRequest,
    expected_port: Option<u16>,
    expected_token: &str,
    tx: &Sender<EngineEvent>,
) -> Vec<u8> {
    if req.has_browser_fetch_headers {
        return http_json_response(403, "Forbidden", r#"{"error":"forbidden"}"#);
    }

    if let Some(host) = req.host.as_deref() {
        if !is_loopback_host(host, expected_port) {
            return http_json_response(403, "Forbidden", r#"{"error":"invalid host"}"#);
        }
    }

    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/health") => http_json_response(200, "OK", r#"{"status":"ok"}"#),
        ("POST", CLAUDE_CODE_HOOK_PATH) => {
            if !is_json_content_type(req.content_type.as_deref()) {
                return http_json_response(
                    415,
                    "Unsupported Media Type",
                    r#"{"error":"unsupported media type"}"#,
                );
            }

            let provided_token = req
                .query
                .as_deref()
                .and_then(|q| query_param(q, "token"))
                .unwrap_or("");
            if expected_token.is_empty()
                || !constant_time_eq(provided_token.as_bytes(), expected_token.as_bytes())
            {
                return http_json_response(401, "Unauthorized", r#"{"error":"unauthorized"}"#);
            }

            match serde_json::from_slice::<ClaudeHookPayload>(&req.body) {
                Ok(payload) => {
                    if let Err(err) = tx.try_send(EngineEvent::ClaudeCodeEvent(payload)) {
                        debug!("Dropping hook event (engine channel busy): {err}");
                    }
                    // Empty JSON object tells Claude Code we have no decision to impose.
                    http_json_response(200, "OK", "{}")
                }
                Err(err) => {
                    debug!("Invalid hook JSON payload: {err}");
                    http_json_response(400, "Bad Request", r#"{"error":"invalid json"}"#)
                }
            }
        }
        (_, CLAUDE_CODE_HOOK_PATH) => http_json_response(
            405,
            "Method Not Allowed",
            r#"{"error":"method not allowed"}"#,
        ),
        _ => http_json_response(404, "Not Found", r#"{"error":"not found"}"#),
    }
}

fn http_json_response(status: u16, reason: &str, body: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::mpsc;

    const TEST_TOKEN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef";

    #[test]
    fn parses_headers_case_insensitively() {
        let raw = b"POST /hooks/claude-code?token=abc&v=1 HTTP/1.1\r\nHost: 127.0.0.1:47892\r\nContent-Type: application/json; charset=utf-8\r\ncontent-length: 42\r\nExpect: 100-continue";
        let parsed = parse_header_block(raw).unwrap();
        assert_eq!(parsed.method, "POST");
        assert_eq!(parsed.path, "/hooks/claude-code");
        assert_eq!(parsed.query.as_deref(), Some("token=abc&v=1"));
        assert_eq!(parsed.content_length, Some(42));
        assert_eq!(
            parsed.content_type.as_deref(),
            Some("application/json; charset=utf-8")
        );
        assert_eq!(parsed.host.as_deref(), Some("127.0.0.1:47892"));
        assert!(!parsed.has_browser_fetch_headers);
        assert!(!parsed.is_chunked);
        assert!(parsed.expect_continue);
    }

    #[test]
    fn decodes_chunked_transfer_encoding() {
        let raw =
            b"7\r\n{\"hook_\r\n19\r\nevent_name\":\"Stop\",\"cwd\":\r\n6\r\n\"/a\"}\n\r\n0\r\n\r\n";
        assert_eq!(
            decode_chunked_body(raw),
            ChunkDecode::Complete(b"{\"hook_event_name\":\"Stop\",\"cwd\":\"/a\"}\n".to_vec())
        );

        let partial = b"5\r\nhel";
        assert_eq!(decode_chunked_body(partial), ChunkDecode::Incomplete);
    }

    #[tokio::test]
    async fn tcp_server_enforces_auth_headers_and_handles_valid_hooks() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (tx, mut rx) = mpsc::channel::<EngineEvent>(16);

        let server_task = tokio::spawn(serve_listener(
            listener,
            Some(addr.port()),
            TEST_TOKEN.to_string(),
            tx,
        ));

        // 1. Health check
        let resp = send_raw(addr, b"GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").await;
        assert!(resp.starts_with("HTTP/1.1 200 OK"));
        assert!(resp.ends_with(r#"{"status":"ok"}"#));

        // 2. Valid Content-Length POST hook with token and application/json
        let body = r#"{"session_id":"s1","hook_event_name":"PreToolUse","cwd":"/work/demo","tool_name":"Edit","tool_input":{"file_path":"/work/demo/src/lib.rs"}}"#;
        let req = format!(
            "POST /hooks/claude-code?token={TEST_TOKEN} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            addr.port(),
            body.len(),
            body
        );
        let resp = send_raw(addr, req.as_bytes()).await;
        assert!(resp.starts_with("HTTP/1.1 200 OK"));
        assert!(resp.ends_with("{}"));

        match rx.recv().await.unwrap() {
            EngineEvent::ClaudeCodeEvent(p) => {
                assert_eq!(p.session_id, "s1");
                assert_eq!(p.hook_event_name, "PreToolUse");
                assert_eq!(p.tool_name.as_deref(), Some("Edit"));
            }
            other => panic!("Unexpected event: {other:?}"),
        }

        // 3. Valid Chunked POST hook
        let chunk_body = r#"{"session_id":"s1","hook_event_name":"SessionEnd"}"#;
        let chunked_req = format!(
            "POST /hooks/claude-code?token={TEST_TOKEN} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n{}\r\n0\r\n\r\n",
            chunk_body.len(),
            chunk_body
        );
        let resp = send_raw(addr, chunked_req.as_bytes()).await;
        assert!(resp.starts_with("HTTP/1.1 200 OK"));

        match rx.recv().await.unwrap() {
            EngineEvent::ClaudeCodeEvent(p) => {
                assert_eq!(p.hook_event_name, "SessionEnd");
            }
            other => panic!("Unexpected event: {other:?}"),
        }

        // 4. Missing or wrong token returns 401
        let unauth = format!(
            "POST /hooks/claude-code HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        let resp = send_raw(addr, unauth.as_bytes()).await;
        assert!(resp.starts_with("HTTP/1.1 401 Unauthorized"));

        let wrong_token = format!(
            "POST /hooks/claude-code?token=wrong HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        let resp = send_raw(addr, wrong_token.as_bytes()).await;
        assert!(resp.starts_with("HTTP/1.1 401 Unauthorized"));

        // 5. Browser Origin or Sec-Fetch-Site returns 403
        let origin_req = format!(
            "POST /hooks/claude-code?token={TEST_TOKEN} HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: https://evil.example\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{{}}"
        );
        let resp = send_raw(addr, origin_req.as_bytes()).await;
        assert!(resp.starts_with("HTTP/1.1 403 Forbidden"));

        let fetch_site_req = format!(
            "POST /hooks/claude-code?token={TEST_TOKEN} HTTP/1.1\r\nHost: 127.0.0.1\r\nSec-Fetch-Site: cross-site\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{{}}"
        );
        let resp = send_raw(addr, fetch_site_req.as_bytes()).await;
        assert!(resp.starts_with("HTTP/1.1 403 Forbidden"));

        // 6. Non-loopback Host returns 403
        let bad_host_req = format!(
            "POST /hooks/claude-code?token={TEST_TOKEN} HTTP/1.1\r\nHost: evil.example\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{{}}"
        );
        let resp = send_raw(addr, bad_host_req.as_bytes()).await;
        assert!(resp.starts_with("HTTP/1.1 403 Forbidden"));

        // 7. text/plain Content-Type returns 415
        let plain_req = format!(
            "POST /hooks/claude-code?token={TEST_TOKEN} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: text/plain\r\nContent-Length: 2\r\n\r\n{{}}"
        );
        let resp = send_raw(addr, plain_req.as_bytes()).await;
        assert!(resp.starts_with("HTTP/1.1 415 Unsupported Media Type"));

        // 8. Malformed JSON with valid auth returns 400
        let bad_req = format!(
            "POST /hooks/claude-code?token={TEST_TOKEN} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: 3\r\n\r\n{{{{{{",
        );
        let resp = send_raw(addr, bad_req.as_bytes()).await;
        assert!(resp.starts_with("HTTP/1.1 400 Bad Request"));

        server_task.abort();
    }

    async fn send_raw(addr: std::net::SocketAddr, bytes: &[u8]) -> String {
        let mut stream = TcpStream::connect(addr).await.unwrap();
        stream.write_all(bytes).await.unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).await.unwrap();
        String::from_utf8(response).unwrap()
    }
}

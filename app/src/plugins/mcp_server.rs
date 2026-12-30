//! Opt-in local MCP server plugin (`McpServer`, Gravecord-native).
//!
//! Listens strictly on `127.0.0.1:<port>` for MCP Streamable HTTP (JSON-RPC 2.0) requests and dispatches
//! explicitly called tools against the Discord REST API through Gravecord's `dc_http::Client`.
//! Never exposes or logs credentials, never bypasses Discord API restrictions, and never runs autonomous
//! background Discord actions.

pub(crate) mod tools;

use crate::net::Update;
use crate::plugins::State;
use dc_http::Client;
use dc_proto::identity::Identity;
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};
use std::future::Future;
use std::net::{IpAddr, SocketAddr};
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, mpsc::UnboundedSender, watch};

pub(crate) const ID: &str = "McpServer";
pub(crate) const DEFAULT_PORT: u16 = 3737;
pub(crate) const STATUS_KEY: &str = "mcp:status";
pub(crate) const FOLDERS_UPDATED_KEY: &str = "mcp:folders_updated";

const SETTING_PORT: &str = "port";
const SETTING_EXPOSED_ACCOUNTS: &str = "exposedAccounts";
const SETTING_DISABLED_TOOLS: &str = "disabledTools";

const MCP_PROTOCOL_VERSION: &str = "2025-03-26";
const MAX_HTTP_HEADER_BYTES: usize = 32 * 1024;
const MAX_HTTP_BODY_BYTES: usize = 4 * 1024 * 1024;
const IO_TIMEOUT: Duration = Duration::from_secs(30);

/// Public, non-secret metadata about a signed-in account known to Gravecord.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AccountInfo {
    pub id: u64,
    pub username: String,
    pub discriminator: String,
}

/// Live configuration snapshot derived from plugin settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Config {
    pub port: u16,
    pub exposed_accounts: BTreeSet<u64>,
    pub disabled_tools: BTreeSet<String>,
}

impl Config {
    pub(crate) fn from_state(state: &State) -> Option<Self> {
        if !state.is_on(ID) {
            return None;
        }
        let port = state
            .value(ID, SETTING_PORT)
            .as_f64()
            .unwrap_or(f64::from(DEFAULT_PORT))
            .clamp(1024.0, 65535.0) as u16;
        let exposed_raw = state
            .value(ID, SETTING_EXPOSED_ACCOUNTS)
            .as_str()
            .unwrap_or("")
            .to_owned();
        let disabled_raw = state
            .value(ID, SETTING_DISABLED_TOOLS)
            .as_str()
            .unwrap_or("")
            .to_owned();
        Some(Self {
            port,
            exposed_accounts: parse_id_set(&exposed_raw),
            disabled_tools: parse_name_set(&disabled_raw),
        })
    }

    pub(crate) fn tool_enabled(&self, name: &str) -> bool {
        !self.disabled_tools.contains(name)
    }

    pub(crate) fn account_exposed(&self, id: u64) -> bool {
        self.exposed_accounts.contains(&id)
    }
}

pub(crate) fn parse_id_set(raw: &str) -> BTreeSet<u64> {
    raw.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse::<u64>().ok())
        .collect()
}

pub(crate) fn format_id_set(ids: &BTreeSet<u64>) -> String {
    ids.iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

pub(crate) fn parse_name_set(raw: &str) -> BTreeSet<String> {
    raw.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

pub(crate) fn format_name_set(names: &BTreeSet<String>) -> String {
    names.iter().cloned().collect::<Vec<_>>().join(",")
}

/// Extensible boxed future returned by tool handlers.
pub(crate) type BoxToolFuture =
    Pin<Box<dyn Future<Output = Result<Value, String>> + Send + 'static>>;

/// Declarative specification for one MCP tool. Adding a new tool is a single entry in `tools::TOOLS`.
pub(crate) struct ToolSpec {
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub read_only: bool,
    pub input_schema: fn() -> Value,
    pub handler: fn(ToolCtx, Value) -> BoxToolFuture,
}

/// Per-call execution context passed to every tool handler.
#[derive(Clone)]
pub(crate) struct ToolCtx {
    pub account_id: u64,
    pub client: Arc<Client>,
    pub is_active_account: bool,
    pub updates: UnboundedSender<Update>,
}

/// Snapshot of known signed-in accounts pushed from the UI thread (never contains tokens).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct AccountsSnapshot {
    pub active_account_id: Option<u64>,
    pub accounts: Vec<AccountInfo>,
}

/// Shared control state between the UI thread and the running MCP server task.
pub(crate) struct Runtime {
    config: Arc<watch::Sender<Config>>,
    accounts: Arc<watch::Sender<AccountsSnapshot>>,
    clients: Arc<Mutex<HashMap<u64, Arc<Client>>>>,
}

impl Runtime {
    pub(crate) fn new(
        config: Config,
        accounts: AccountsSnapshot,
    ) -> (Self, watch::Receiver<Config>, watch::Receiver<AccountsSnapshot>) {
        let (cfg_tx, cfg_rx) = watch::channel(config);
        let (acc_tx, acc_rx) = watch::channel(accounts);
        (
            Self {
                config: Arc::new(cfg_tx),
                accounts: Arc::new(acc_tx),
                clients: Arc::new(Mutex::new(HashMap::new())),
            },
            cfg_rx,
            acc_rx,
        )
    }

    pub(crate) fn update_config(&self, config: Config) {
        let _ = self.config.send(config);
    }

    pub(crate) fn update_accounts(&self, accounts: AccountsSnapshot) {
        let _ = self.accounts.send(accounts);
    }

    pub(crate) fn clients(&self) -> Arc<Mutex<HashMap<u64, Arc<Client>>>> {
        Arc::clone(&self.clients)
    }
}

/// Control messages sent from the UI to the background server task.
pub(crate) enum ServerMsg {
    Config(Config),
    Accounts(AccountsSnapshot),
    Stop,
}

/// Starts the MCP HTTP listener on `127.0.0.1:<port>` and serves requests until `ServerMsg::Stop` or channel close.
pub(crate) async fn run(
    updates: UnboundedSender<Update>,
    port: u16,
    initial_config: Config,
    initial_accounts: AccountsSnapshot,
    mut control: tokio::sync::mpsc::UnboundedReceiver<ServerMsg>,
) {
    let addr = SocketAddr::from((IpAddr::from([127, 0, 0, 1]), port));
    let listener = match TcpListener::bind(addr).await {
        Ok(listener) => listener,
        Err(error) => {
            send_status(
                &updates,
                json!({
                    "state": "error",
                    "port": port,
                    "error": format!("failed to bind 127.0.0.1:{port}: {error}"),
                }),
            );
            return;
        }
    };

    let actual_port = listener.local_addr().map_or(port, |a| a.port());
    send_status(
        &updates,
        json!({
            "state": "listening",
            "port": actual_port,
            "url": format!("http://127.0.0.1:{actual_port}/mcp"),
        }),
    );

    let (runtime, cfg_rx, acc_rx) = Runtime::new(initial_config, initial_accounts);
    let clients = runtime.clients();

    loop {
        tokio::select! {
            msg = control.recv() => match msg {
                Some(ServerMsg::Config(cfg)) => {
                    // Drop cached REST clients for accounts that are no longer exposed.
                    let mut cache = clients.lock().await;
                    cache.retain(|id, _| cfg.account_exposed(*id));
                    drop(cache);
                    runtime.update_config(cfg);
                }
                Some(ServerMsg::Accounts(accounts)) => {
                    let known: BTreeSet<u64> = accounts.accounts.iter().map(|a| a.id).collect();
                    let mut cache = clients.lock().await;
                    cache.retain(|id, _| known.contains(id));
                    drop(cache);
                    runtime.update_accounts(accounts);
                }
                Some(ServerMsg::Stop) | None => break,
            },
            accepted = listener.accept() => {
                let (stream, _peer) = match accepted {
                    Ok(pair) => pair,
                    Err(_) => continue,
                };
                let cfg_rx = cfg_rx.clone();
                let acc_rx = acc_rx.clone();
                let clients = Arc::clone(&clients);
                let updates = updates.clone();
                tokio::spawn(async move {
                    let _ = handle_connection(stream, cfg_rx, acc_rx, clients, updates).await;
                });
            }
        }
    }

    send_status(&updates, json!({ "state": "stopped", "port": actual_port }));
}

fn send_status(updates: &UnboundedSender<Update>, body: Value) {
    let _ = updates.send(Update::Fetched {
        key: STATUS_KEY.to_owned(),
        body,
    });
}

async fn resolve_client(
    account_id: u64,
    active_account_id: Option<u64>,
    clients: &Mutex<HashMap<u64, Arc<Client>>>,
) -> Result<(Arc<Client>, bool), String> {
    if active_account_id == Some(account_id)
        && let Some(active) = crate::net::signed_in_client()
    {
        return Ok((active, true));
    }
    if let Some(cached) = clients.lock().await.get(&account_id).cloned() {
        return Ok((cached, active_account_id == Some(account_id)));
    }
    let entry = dc_auth::credentials::account_entry(&account_id.to_string());
    let token = dc_auth::credentials::Store::app()
        .load(&entry)
        .map_err(|_| format!("could not read stored session for account {account_id}"))?
        .ok_or_else(|| {
            format!(
                "no stored session found for account {account_id}; sign in to that account first"
            )
        })?;
    let client = Client::new(token, Identity::new())
        .map_err(|e| format!("failed to initialize Discord client: {}", sanitize_error(&e.to_string())))?;
    let client = Arc::new(client);
    clients.lock().await.insert(account_id, Arc::clone(&client));
    Ok((client, active_account_id == Some(account_id)))
}

fn resolve_account_id(
    args: &Value,
    config: &Config,
    accounts: &AccountsSnapshot,
) -> Result<u64, String> {
    if let Some(raw) = args.get("account_id").and_then(Value::as_str) {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            let id = trimmed
                .parse::<u64>()
                .map_err(|_| "invalid account_id: expected numeric Discord user ID".to_owned())?;
            if !config.account_exposed(id) {
                return Err(format!(
                    "account {id} is not exposed by the McpServer plugin settings"
                ));
            }
            return Ok(id);
        }
    }
    if config.exposed_accounts.is_empty() {
        return Err(
            "no accounts are exposed in the McpServer plugin settings; enable at least one account"
                .to_owned(),
        );
    }
    if config.exposed_accounts.len() == 1 {
        return Ok(*config.exposed_accounts.iter().next().unwrap());
    }
    if let Some(active) = accounts.active_account_id
        && config.account_exposed(active)
    {
        return Ok(active);
    }
    Err(
        "multiple accounts are exposed; pass account_id explicitly (call list_accounts to see exposed IDs)"
            .to_owned(),
    )
}

/// Dispatches one JSON-RPC 2.0 request/notification value. Returns `None` for notifications.
pub(crate) async fn dispatch_rpc(
    request: &Value,
    config: &Config,
    accounts: &AccountsSnapshot,
    clients: &Mutex<HashMap<u64, Arc<Client>>>,
    updates: &UnboundedSender<Update>,
) -> Option<Value> {
    let id = request.get("id").cloned();
    let is_notification = id.is_none();

    if request.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Some(rpc_error(
            id.unwrap_or(Value::Null),
            -32600,
            "invalid request: jsonrpc must be \"2.0\"",
        ));
    }
    let Some(method) = request.get("method").and_then(Value::as_str) else {
        return Some(rpc_error(
            id.unwrap_or(Value::Null),
            -32600,
            "invalid request: missing method",
        ));
    };
    let params = request.get("params").cloned().unwrap_or_else(|| json!({}));

    match method {
        "notifications/initialized" | "notifications/cancelled" => None,
        "initialize" => {
            if is_notification {
                return None;
            }
            Some(rpc_ok(
                id.unwrap_or(Value::Null),
                json!({
                    "protocolVersion": MCP_PROTOCOL_VERSION,
                    "capabilities": {
                        "tools": {
                            "listChanged": false
                        }
                    },
                    "serverInfo": {
                        "name": "gravecord-mcp",
                        "version": env!("CARGO_PKG_VERSION"),
                    }
                }),
            ))
        }
        "ping" => {
            if is_notification {
                return None;
            }
            Some(rpc_ok(id.unwrap_or(Value::Null), json!({})))
        }
        "tools/list" => {
            if is_notification {
                return None;
            }
            let list: Vec<Value> = tools::TOOLS
                .iter()
                .filter(|spec| config.tool_enabled(spec.name))
                .map(|spec| {
                    json!({
                        "name": spec.name,
                        "description": spec.description,
                        "inputSchema": (spec.input_schema)(),
                    })
                })
                .collect();
            Some(rpc_ok(id.unwrap_or(Value::Null), json!({ "tools": list })))
        }
        "tools/call" => {
            if is_notification {
                return None;
            }
            let req_id = id.unwrap_or(Value::Null);
            let Some(name) = params.get("name").and_then(Value::as_str) else {
                return Some(rpc_error(req_id, -32602, "missing tool name"));
            };
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let Some(spec) = tools::find_tool(name) else {
                return Some(rpc_error(
                    req_id,
                    -32602,
                    &format!("unknown tool: {name}"),
                ));
            };
            if !config.tool_enabled(spec.name) {
                return Some(rpc_error(
                    req_id,
                    -32602,
                    &format!("tool is disabled in McpServer settings: {name}"),
                ));
            }
            // Local read-only tools do not hit Discord REST and do not need a client.
            if spec.name == "list_accounts" {
                let result = list_accounts_value(config, accounts);
                return Some(rpc_ok(req_id, tool_ok(result)));
            }
            if spec.name == "list_permission_flags" {
                let result = tools::permission_flags_json();
                return Some(rpc_ok(req_id, tool_ok(result)));
            }
            let account_id = match resolve_account_id(&args, config, accounts) {
                Ok(id) => id,
                Err(msg) => return Some(rpc_ok(req_id, tool_err(&msg))),
            };
            let (client, is_active_account) =
                match resolve_client(account_id, accounts.active_account_id, clients).await {
                    Ok(pair) => pair,
                    Err(msg) => return Some(rpc_ok(req_id, tool_err(&sanitize_error(&msg)))),
                };
            let ctx = ToolCtx {
                account_id,
                client,
                is_active_account,
                updates: updates.clone(),
            };
            let outcome = (spec.handler)(ctx, args).await;
            let payload = match outcome {
                Ok(value) => tool_ok(value),
                Err(msg) => tool_err(&sanitize_error(&msg)),
            };
            Some(rpc_ok(req_id, payload))
        }
        _ => {
            if is_notification {
                return None;
            }
            Some(rpc_error(
                id.unwrap_or(Value::Null),
                -32601,
                &format!("method not found: {method}"),
            ))
        }
    }
}

fn list_accounts_value(config: &Config, accounts: &AccountsSnapshot) -> Value {
    let items: Vec<Value> = accounts
        .accounts
        .iter()
        .filter(|a| config.account_exposed(a.id))
        .map(|a| {
            json!({
                "id": a.id.to_string(),
                "username": a.username,
                "discriminator": a.discriminator,
                "active": accounts.active_account_id == Some(a.id),
            })
        })
        .collect();
    json!({
        "accounts": items,
        "count": items.len(),
    })
}

fn rpc_ok(id: Value, result: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result,
    })
}

fn rpc_error(id: Value, code: i64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message,
        }
    })
}

fn tool_ok(value: Value) -> Value {
    let text = serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string());
    json!({
        "content": [{ "type": "text", "text": text }],
        "isError": false,
    })
}

fn tool_err(message: &str) -> Value {
    json!({
        "content": [{ "type": "text", "text": message }],
        "isError": true,
    })
}

/// Best-effort scrubber so accidental credential-like strings never reach MCP clients or logs.
pub(crate) fn sanitize_error(raw: &str) -> String {
    let mut out = raw.to_owned();
    for needle in ["Authorization", "authorization", "token", "Token", "Bearer "] {
        if let Some(idx) = out.find(needle) {
            let after = &out[idx + needle.len()..];
            if after.starts_with(':') || after.starts_with('=') || needle == "Bearer " {
                out.truncate(idx);
                out.push_str("[redacted]");
                break;
            }
        }
    }
    out
}

fn is_loopback_origin(origin: &str) -> bool {
    let trimmed = origin.trim();
    let Ok(url) = reqwest::Url::parse(trimmed) else {
        return false;
    };
    matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"))
}

struct HttpRequest {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl HttpRequest {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

async fn read_http_request(stream: &mut TcpStream) -> Result<Option<HttpRequest>, (u16, &'static str)> {
    let mut buf = Vec::with_capacity(4096);
    let mut temp = [0u8; 4096];
    let header_end = loop {
        if let Some(pos) = find_header_end(&buf) {
            break pos;
        }
        if buf.len() > MAX_HTTP_HEADER_BYTES {
            return Err((431, "Request Header Fields Too Large"));
        }
        let n = tokio::time::timeout(IO_TIMEOUT, stream.read(&mut temp))
            .await
            .map_err(|_| (408, "Request Timeout"))?
            .map_err(|_| (400, "Bad Request"))?;
        if n == 0 {
            if buf.is_empty() {
                return Ok(None);
            }
            return Err((400, "Bad Request"));
        }
        buf.extend_from_slice(&temp[..n]);
    };

    let head = std::str::from_utf8(&buf[..header_end]).map_err(|_| (400, "Bad Request"))?;
    let mut lines = head.split("\r\n");
    let request_line = lines.next().ok_or((400, "Bad Request"))?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next().ok_or((400, "Bad Request"))?.to_owned();
    let target = parts.next().ok_or((400, "Bad Request"))?;
    let path = target.split('?').next().unwrap_or(target).to_owned();

    let mut headers = Vec::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_owned(), v.trim().to_owned()));
        }
    }

    let content_length = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.parse::<usize>().ok());

    let mut body = buf[header_end + 4..].to_vec();
    if let Some(len) = content_length {
        if len > MAX_HTTP_BODY_BYTES {
            return Err((413, "Payload Too Large"));
        }
        while body.len() < len {
            let need = (len - body.len()).min(temp.len());
            let n = tokio::time::timeout(IO_TIMEOUT, stream.read(&mut temp[..need]))
                .await
                .map_err(|_| (408, "Request Timeout"))?
                .map_err(|_| (400, "Bad Request"))?;
            if n == 0 {
                return Err((400, "Bad Request"));
            }
            body.extend_from_slice(&temp[..n]);
        }
        body.truncate(len);
    } else if headers
        .iter()
        .any(|(k, v)| k.eq_ignore_ascii_case("transfer-encoding") && v.to_ascii_lowercase().contains("chunked"))
    {
        body = read_chunked_body(stream, body).await?;
    }

    Ok(Some(HttpRequest {
        method,
        path,
        headers,
        body,
    }))
}

async fn read_chunked_body(
    stream: &mut TcpStream,
    mut buf: Vec<u8>,
) -> Result<Vec<u8>, (u16, &'static str)> {
    let mut out = Vec::new();
    let mut temp = [0u8; 4096];
    loop {
        let crlf = loop {
            if let Some(pos) = buf.windows(2).position(|w| w == b"\r\n") {
                break pos;
            }
            let n = tokio::time::timeout(IO_TIMEOUT, stream.read(&mut temp))
                .await
                .map_err(|_| (408, "Request Timeout"))?
                .map_err(|_| (400, "Bad Request"))?;
            if n == 0 {
                return Err((400, "Bad Request"));
            }
            buf.extend_from_slice(&temp[..n]);
        };
        let size_line = std::str::from_utf8(&buf[..crlf]).map_err(|_| (400, "Bad Request"))?;
        let size_hex = size_line.split(';').next().unwrap_or("").trim();
        let size = usize::from_str_radix(size_hex, 16).map_err(|_| (400, "Bad Request"))?;
        buf.drain(..crlf + 2);
        if size == 0 {
            return Ok(out);
        }
        if out.len() + size > MAX_HTTP_BODY_BYTES {
            return Err((413, "Payload Too Large"));
        }
        while buf.len() < size + 2 {
            let n = tokio::time::timeout(IO_TIMEOUT, stream.read(&mut temp))
                .await
                .map_err(|_| (408, "Request Timeout"))?
                .map_err(|_| (400, "Bad Request"))?;
            if n == 0 {
                return Err((400, "Bad Request"));
            }
            buf.extend_from_slice(&temp[..n]);
        }
        out.extend_from_slice(&buf[..size]);
        buf.drain(..size + 2);
    }
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

async fn write_response(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    content_type: &str,
    body: &[u8],
) -> std::io::Result<()> {
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes()).await?;
    if !body.is_empty() {
        stream.write_all(body).await?;
    }
    stream.flush().await
}

async fn handle_connection(
    mut stream: TcpStream,
    cfg_rx: watch::Receiver<Config>,
    acc_rx: watch::Receiver<AccountsSnapshot>,
    clients: Arc<Mutex<HashMap<u64, Arc<Client>>>>,
    updates: UnboundedSender<Update>,
) -> std::io::Result<()> {
    let req = match read_http_request(&mut stream).await {
        Ok(Some(req)) => req,
        Ok(None) => return Ok(()),
        Err((status, reason)) => {
            let body = json!({ "error": reason }).to_string();
            return write_response(&mut stream, status, reason, "application/json", body.as_bytes())
                .await;
        }
    };

    if let Some(origin) = req.header("origin")
        && !is_loopback_origin(origin)
    {
        let body = json!({ "error": "forbidden origin" }).to_string();
        return write_response(&mut stream, 403, "Forbidden", "application/json", body.as_bytes())
            .await;
    }

    if req.method == "GET" && req.path == "/health" {
        let body = json!({ "ok": true, "server": "gravecord-mcp" }).to_string();
        return write_response(&mut stream, 200, "OK", "application/json", body.as_bytes()).await;
    }

    if req.path != "/mcp" && req.path != "/" {
        let body = json!({ "error": "not found" }).to_string();
        return write_response(&mut stream, 404, "Not Found", "application/json", body.as_bytes())
            .await;
    }

    if req.method != "POST" {
        let body = json!({ "error": "method not allowed; POST JSON-RPC 2.0 to /mcp" }).to_string();
        return write_response(
            &mut stream,
            405,
            "Method Not Allowed",
            "application/json",
            body.as_bytes(),
        )
        .await;
    }

    let parsed: Value = match serde_json::from_slice(&req.body) {
        Ok(val) => val,
        Err(_) => {
            let body = rpc_error(Value::Null, -32700, "parse error: invalid JSON").to_string();
            return write_response(
                &mut stream,
                400,
                "Bad Request",
                "application/json",
                body.as_bytes(),
            )
            .await;
        }
    };

    let config = cfg_rx.borrow().clone();
    let accounts = acc_rx.borrow().clone();

    let response = if let Some(batch) = parsed.as_array() {
        let mut replies = Vec::new();
        for item in batch {
            if let Some(reply) = dispatch_rpc(item, &config, &accounts, &clients, &updates).await {
                replies.push(reply);
            }
        }
        if replies.is_empty() {
            None
        } else {
            Some(Value::Array(replies))
        }
    } else {
        dispatch_rpc(&parsed, &config, &accounts, &clients, &updates).await
    };

    match response {
        Some(body_val) => {
            let body = body_val.to_string();
            write_response(&mut stream, 200, "OK", "application/json", body.as_bytes()).await
        }
        None => write_response(&mut stream, 202, "Accepted", "text/plain", b"").await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> Config {
        Config {
            port: DEFAULT_PORT,
            exposed_accounts: [1001, 2002].into_iter().collect(),
            disabled_tools: BTreeSet::new(),
        }
    }

    fn test_accounts() -> AccountsSnapshot {
        AccountsSnapshot {
            active_account_id: Some(1001),
            accounts: vec![
                AccountInfo {
                    id: 1001,
                    username: "alice".to_owned(),
                    discriminator: "0".to_owned(),
                },
                AccountInfo {
                    id: 2002,
                    username: "bob".to_owned(),
                    discriminator: "0".to_owned(),
                },
                AccountInfo {
                    id: 3003,
                    username: "hidden".to_owned(),
                    discriminator: "0".to_owned(),
                },
            ],
        }
    }

    #[test]
    fn config_parses_ids_and_disabled_tools() {
        let mut state = State::default();
        assert!(Config::from_state(&state).is_none());
        state.set_enabled(ID, true);
        state.set_value(ID, SETTING_PORT, &json!(4242));
        state.set_value(ID, SETTING_EXPOSED_ACCOUNTS, &json!("111, 222\n333"));
        state.set_value(ID, SETTING_DISABLED_TOOLS, &json!("ban_member,kick_member"));
        let cfg = Config::from_state(&state).unwrap();
        assert_eq!(cfg.port, 4242);
        assert_eq!(cfg.exposed_accounts, [111, 222, 333].into_iter().collect());
        assert!(!cfg.tool_enabled("ban_member"));
        assert!(!cfg.tool_enabled("kick_member"));
        assert!(cfg.tool_enabled("list_servers"));
    }

    #[test]
    fn origin_check_allows_only_loopback() {
        assert!(is_loopback_origin("http://127.0.0.1:3737"));
        assert!(is_loopback_origin("http://localhost:8080"));
        assert!(is_loopback_origin("http://[::1]:3000"));
        assert!(!is_loopback_origin("https://evil.example"));
        assert!(!is_loopback_origin("null"));
    }

    #[test]
    fn sanitize_error_redacts_token_fields() {
        let msg = sanitize_error("request failed Authorization: secret-token-value");
        assert!(!msg.contains("secret-token-value"));
        assert!(msg.contains("[redacted]"));
    }

    #[tokio::test]
    async fn initialize_and_tools_list_respect_disabled_tools() {
        let mut cfg = test_config();
        cfg.disabled_tools.insert("delete_channel".to_owned());
        let accounts = test_accounts();
        let clients = Mutex::new(HashMap::new());
        let (updates, _rx) = tokio::sync::mpsc::unbounded_channel();

        let init = dispatch_rpc(
            &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} }),
            &cfg,
            &accounts,
            &clients,
            &updates,
        )
        .await
        .unwrap();
        assert_eq!(init["result"]["serverInfo"]["name"], "gravecord-mcp");

        let list = dispatch_rpc(
            &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {} }),
            &cfg,
            &accounts,
            &clients,
            &updates,
        )
        .await
        .unwrap();
        let names: Vec<&str> = list["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert!(names.contains(&"list_servers"));
        assert!(names.contains(&"move_guild"));
        assert!(names.contains(&"group_guilds"));
        assert!(names.contains(&"ungroup_guild"));
        assert!(!names.contains(&"delete_channel"));

        let call_disabled = dispatch_rpc(
            &json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": { "name": "delete_channel", "arguments": { "channel_id": "1" } }
            }),
            &cfg,
            &accounts,
            &clients,
            &updates,
        )
        .await
        .unwrap();
        assert!(call_disabled["error"]["message"].as_str().unwrap().contains("disabled"));
    }

    #[tokio::test]
    async fn list_accounts_only_returns_exposed_accounts_without_secrets() {
        let cfg = test_config();
        let accounts = test_accounts();
        let clients = Mutex::new(HashMap::new());
        let (updates, _rx) = tokio::sync::mpsc::unbounded_channel();

        let resp = dispatch_rpc(
            &json!({
                "jsonrpc": "2.0",
                "id": 4,
                "method": "tools/call",
                "params": { "name": "list_accounts", "arguments": {} }
            }),
            &cfg,
            &accounts,
            &clients,
            &updates,
        )
        .await
        .unwrap();
        let text = resp["result"]["content"][0]["text"].as_str().unwrap();
        let parsed: Value = serde_json::from_str(text).unwrap();
        assert_eq!(parsed["count"], 2);
        assert!(!text.contains("hidden"));
        assert!(!text.contains("token"));
    }
}

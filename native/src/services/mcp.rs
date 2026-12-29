// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Minimal MCP (Model Context Protocol) server over stdio JSON-RPC 2.0.
// Exposes the running app's loopback Local API as MCP tools. No GUI required.
use serde_json::{json, Value};
use std::io::{BufRead, Write};

pub const PROTOCOL_VERSION: &str = "2024-11-05";

/// Loopback HTTP call to the app's Local API (plain HTTP on 127.0.0.1, bearer token).
pub fn api_call(port: u16, token: &str, method: &str, path: &str, body: Option<&str>) -> Result<(u16, String), String> {
    use std::io::Read;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port))
        .map_err(|e| format!("Could not reach the TwinDesk Native local API on 127.0.0.1:{port}: {e}. Start the app and turn on Local API (Web & Mesh → Local API)."))?;
    let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(10)));
    let b = body.unwrap_or("");
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{b}",
        b.len()
    );
    s.write_all(req.as_bytes()).map_err(|e| format!("Could not send request: {e}"))?;
    let mut resp = String::new();
    s.read_to_string(&mut resp).map_err(|e| format!("Could not read response: {e}"))?;
    let (head, body) = resp.split_once("\r\n\r\n").ok_or_else(|| "Malformed response from the local API".to_string())?;
    let status = head.lines().next().and_then(|l| l.split_whitespace().nth(1)).and_then(|c| c.parse::<u16>().ok()).unwrap_or(0);
    Ok((status, body.to_string()))
}

/// Read the API port and token for a profile from its data.json.
pub fn profile_api(profile: &str) -> (u16, String) {
    let paths = crate::store::Paths::new(profile);
    let data: Value = std::fs::read_to_string(&paths.data_file).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null);
    let settings = &data["settings"];
    let port = settings["local_api_port"].as_u64().unwrap_or(47811) as u16;
    let token = settings["local_api_token"].as_str().unwrap_or("").to_string();
    (port, token)
}

/// The MCP tool catalogue exposed by TwinDesk Native.
pub fn tools() -> Vec<Value> {
    vec![
        json!({
            "name": "twindesk_status",
            "description": "Get TwinDesk Native status: version, computer name, connected peer, clipboard/transfer counts and API counters.",
            "inputSchema": {"type": "object", "properties": {}, "additionalProperties": false}
        }),
        json!({
            "name": "twindesk_peers",
            "description": "List active peer links (id, name, address, primary flag).",
            "inputSchema": {"type": "object", "properties": {}, "additionalProperties": false}
        }),
        json!({
            "name": "twindesk_files",
            "description": "List files in the Received folder with sizes.",
            "inputSchema": {"type": "object", "properties": {}, "additionalProperties": false}
        }),
        json!({
            "name": "twindesk_send_files",
            "description": "Queue local files or folders on the File Shelf of the running TwinDesk Native app, or Flick them to the connected computer. Paths are resolved on the computer running TwinDesk Native.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "paths": {"type": "array", "items": {"type": "string"}, "description": "Absolute local file or folder paths"},
                    "flick": {"type": "boolean", "description": "Send immediately when a computer is connected (optional)"}
                },
                "required": ["paths"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "twindesk_activity",
            "description": "Return the most recent TwinDesk Native activity entries.",
            "inputSchema": {"type": "object", "properties": {}, "additionalProperties": false}
        }),
        json!({
            "name": "twindesk_drop",
            "description": "Send a Drop message to the connected computer (or into this computer's Drop inbox when no peer is connected).",
            "inputSchema": {
                "type": "object",
                "properties": {"text": {"type": "string", "description": "Message text to send"}},
                "required": ["text"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "twindesk_plugins",
            "description": "List plugin manifests (name, version, enabled) and their declarative actions.",
            "inputSchema": {"type": "object", "properties": {}, "additionalProperties": false}
        }),
        json!({
            "name": "twindesk_routes",
            "description": "Show per-channel routing (files, terminal, input, drive): configured peer id and resolved target name.",
            "inputSchema": {"type": "object", "properties": {}, "additionalProperties": false}
        }),
        json!({
            "name": "twindesk_input",
            "description": "Send remote input to the routed input computer: click_left, click_right, move (x,y), drag (x,y + value \"x2,y2\"), wheel (value), text (value) or key (value like ctrl+a). The target must allow remote control.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "kind": {"type": "string", "description": "click_left, click_right, move, drag, wheel, text or key"},
                    "x": {"type": "number", "description": "Normalised x (0..1) for click/move/drag start"},
                    "y": {"type": "number", "description": "Normalised y (0..1) for click/move/drag start"},
                    "value": {"type": "string", "description": "Key combo, text, wheel delta or drag end \"x2,y2\""}
                },
                "required": ["kind"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "twindesk_notify",
            "description": "Raise a notification on this computer (inbox + Windows toast when enabled).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "title": {"type": "string", "description": "Notification title"},
                    "body": {"type": "string", "description": "Notification text"},
                    "kind": {"type": "string", "description": "info, good, warn or bad (optional)"}
                },
                "required": ["title", "body"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "twindesk_clipboard",
            "description": "Put text on this computer's clipboard and sync it to the connected peer when clipboard sync is on.",
            "inputSchema": {
                "type": "object",
                "properties": {"text": {"type": "string", "description": "Text to place on the clipboard"}},
                "required": ["text"],
                "additionalProperties": false
            }
        }),
    ]
}

type Caller<'a> = &'a dyn Fn(&str, &str, Option<&str>) -> Result<(u16, String), String>;

fn call_tool(params: &Value, call: Caller) -> Result<Value, (i32, String)> {
    let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
    let args = params.get("arguments").cloned().unwrap_or(Value::Null);
    let text_arg = args.get("text").and_then(|t| t.as_str()).map(|s| s.trim().to_string()).unwrap_or_default();
    let (method, path, body): (&str, &str, Option<String>) = match name {
        "twindesk_status" => ("GET", "/v1/status", None),
        "twindesk_peers" => ("GET", "/v1/peers", None),
        "twindesk_files" => ("GET", "/v1/files", None),
        "twindesk_activity" => ("GET", "/v1/activity", None),
        "twindesk_plugins" => ("GET", "/v1/plugins", None),
        "twindesk_input" => {
            let kind = args.get("kind").and_then(|t| t.as_str()).unwrap_or("").trim().to_lowercase();
            if kind.is_empty() {
                return Err((-32602, "Tool twindesk_input needs a \"kind\" argument".into()));
            }
            let mut payload = json!({"kind": kind});
            if let Some(x) = args.get("x").and_then(|v| v.as_f64()) { payload["x"] = json!(x); }
            if let Some(y) = args.get("y").and_then(|v| v.as_f64()) { payload["y"] = json!(y); }
            if let Some(v) = args.get("value").and_then(|v| v.as_str()) { payload["value"] = json!(v); }
            ("POST", "/v1/input", Some(payload.to_string()))
        }
        "twindesk_notify" => {
            let title = args.get("title").and_then(|t| t.as_str()).unwrap_or("").trim().to_string();
            let body_text = args.get("body").and_then(|t| t.as_str()).unwrap_or("").trim().to_string();
            if title.is_empty() || body_text.is_empty() {
                return Err((-32602, "Tool twindesk_notify needs non-empty \"title\" and \"body\" arguments".into()));
            }
            let kind = args.get("kind").and_then(|t| t.as_str()).unwrap_or("info").to_string();
            ("POST", "/v1/notify", Some(json!({"title": title, "body": body_text, "kind": kind}).to_string()))
        }
        "twindesk_routes" => ("GET", "/v1/routes", None),
        "twindesk_send_files" => {
            let paths: Vec<String> = args.get("paths").and_then(|p| p.as_array())
                .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.trim().to_string())).filter(|s| !s.is_empty()).collect())
                .unwrap_or_default();
            if paths.is_empty() {
                return Err((-32602, "Tool twindesk_send_files needs a non-empty \"paths\" array".into()));
            }
            let flick = args.get("flick").and_then(|v| v.as_bool()).unwrap_or(false);
            ("POST", "/v1/files/send", Some(json!({"paths": paths, "flick": flick}).to_string()))
        }
        "twindesk_drop" | "twindesk_clipboard" => {
            if text_arg.is_empty() {
                return Err((-32602, format!("Tool {name} needs a non-empty \"text\" argument")));
            }
            let path = if name == "twindesk_drop" { "/v1/drop" } else { "/v1/clipboard" };
            ("POST", path, Some(json!({"text": text_arg}).to_string()))
        }
        other => return Err((-32602, format!("Unknown tool: {other}"))),
    };
    match call(method, path, body.as_deref()) {
        Ok((status, body)) => Ok(json!({
            "content": [{"type": "text", "text": body}],
            "isError": status != 200
        })),
        Err(e) => Ok(json!({
            "content": [{"type": "text", "text": e}],
            "isError": true
        })),
    }
}

/// Handle one JSON-RPC line. Returns None for notifications (no response expected).
pub fn handle_line(line: &str, call: Caller) -> Option<String> {
    let req: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => return Some(json!({"jsonrpc": "2.0", "id": Value::Null, "error": {"code": -32700, "message": format!("Parse error: {e}")}}).to_string()),
    };
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
    if id.is_none() || method.starts_with("notifications/") {
        return None;
    }
    let params = req.get("params").cloned().unwrap_or(Value::Null);
    let outcome: Result<Value, (i32, String)> = match method {
        "initialize" => Ok(json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "twindesk-native", "version": crate::app::VERSION}
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": tools()})),
        "tools/call" => call_tool(&params, call),
        other => Err((-32601, format!("Method not found: {other}"))),
    };
    let id = id.unwrap_or(Value::Null);
    Some(match outcome {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}).to_string(),
        Err((code, message)) => json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}}).to_string(),
    })
}

/// Run the stdio MCP loop against the profile's Local API until stdin closes.
pub fn serve(profile: &str) -> i32 {
    let (port, token) = profile_api(profile);
    let call = |m: &str, p: &str, b: Option<&str>| api_call(port, &token, m, p, b);
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = match line { Ok(l) => l, Err(_) => break };
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = handle_line(&line, &call) {
            let _ = writeln!(out, "{reply}");
            let _ = out.flush();
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stub(method: &str, path: &str, _body: Option<&str>) -> Result<(u16, String), String> {
        Ok((200, format!("{{\"ok\":true,\"method\":\"{method}\",\"path\":\"{path}\"}}")))
    }

    #[test]
    fn mcp_initialize_and_tools_list() {
        let init = handle_line("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{}}", &stub).unwrap();
        let v: Value = serde_json::from_str(&init).unwrap();
        assert_eq!(v["result"]["protocolVersion"], PROTOCOL_VERSION);
        assert_eq!(v["result"]["serverInfo"]["name"], "twindesk-native");
        let list = handle_line("{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}", &stub).unwrap();
        let v: Value = serde_json::from_str(&list).unwrap();
        let names: Vec<String> = v["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
        assert_eq!(names.len(), 11);
        assert!(names.contains(&"twindesk_send_files".to_string()));
        assert!(names.contains(&"twindesk_status".to_string()));
        assert!(names.contains(&"twindesk_drop".to_string()));
        assert!(names.contains(&"twindesk_plugins".to_string()));
        assert!(names.contains(&"twindesk_routes".to_string()));
        assert!(names.contains(&"twindesk_notify".to_string()));
        assert!(names.contains(&"twindesk_input".to_string()));
        // Notification gets no reply.
        assert!(handle_line("{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}", &stub).is_none());
        // Ping and unknown method.
        let pong = handle_line("{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"ping\"}", &stub).unwrap();
        assert!(pong.contains("\"result\""));
        let bad = handle_line("{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"nope\"}", &stub).unwrap();
        assert!(bad.contains("-32601"));
    }

    #[test]
    fn mcp_send_files_tool_posts_paths() {
        let seen = std::cell::RefCell::new(Vec::<(String, String, Option<String>)>::new());
        let rec = |m: &str, p: &str, b: Option<&str>| -> Result<(u16, String), String> {
            seen.borrow_mut().push((m.to_string(), p.to_string(), b.map(|s| s.to_string())));
            Ok((200, "{\"ok\":true}".to_string()))
        };
        let ok = handle_line("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"twindesk_send_files\",\"arguments\":{\"paths\":[\"C:/a.txt\",\" \",\"C:/b.png\"],\"flick\":true}}}", &rec).unwrap();
        assert!(ok.contains("\"result\"") && !ok.contains("\"isError\":true"));
        let calls = seen.borrow();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].0, "POST");
        assert_eq!(calls[0].1, "/v1/files/send");
        let body: Value = serde_json::from_str(calls[0].2.as_deref().unwrap()).unwrap();
        assert_eq!(body["paths"], json!(["C:/a.txt", "C:/b.png"]));
        assert_eq!(body["flick"], true);
        drop(calls);
        let bad = handle_line("{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"twindesk_send_files\",\"arguments\":{\"paths\":[]}}}", &rec).unwrap();
        assert!(bad.contains("-32602"));
        assert_eq!(seen.borrow().len(), 1);
    }

    #[test]
    fn mcp_tools_call_routes_to_local_api() {
        let status = handle_line("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"twindesk_status\",\"arguments\":{}}}", &stub).unwrap();
        let v: Value = serde_json::from_str(&status).unwrap();
        assert_eq!(v["result"]["isError"], false);
        assert!(v["result"]["content"][0]["text"].as_str().unwrap().contains("/v1/status"));
        let plugins = handle_line("{\"jsonrpc\":\"2.0\",\"id\":5,\"method\":\"tools/call\",\"params\":{\"name\":\"twindesk_plugins\",\"arguments\":{}}}", &stub).unwrap();
        assert!(plugins.contains("/v1/plugins"));
        let routes = handle_line("{\"jsonrpc\":\"2.0\",\"id\":6,\"method\":\"tools/call\",\"params\":{\"name\":\"twindesk_routes\",\"arguments\":{}}}", &stub).unwrap();
        assert!(routes.contains("/v1/routes"));
        let input = handle_line("{\"jsonrpc\":\"2.0\",\"id\":9,\"method\":\"tools/call\",\"params\":{\"name\":\"twindesk_input\",\"arguments\":{\"kind\":\"key\",\"value\":\"enter\"}}}", &stub).unwrap();
        assert!(input.contains("/v1/input"));
        let input_bad = handle_line("{\"jsonrpc\":\"2.0\",\"id\":10,\"method\":\"tools/call\",\"params\":{\"name\":\"twindesk_input\",\"arguments\":{}}}", &stub).unwrap();
        assert!(input_bad.contains("-32602"));
        let notify = handle_line("{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"tools/call\",\"params\":{\"name\":\"twindesk_notify\",\"arguments\":{\"title\":\"Hi\",\"body\":\"There\"}}}", &stub).unwrap();
        assert!(notify.contains("/v1/notify"));
        let notify_bad = handle_line("{\"jsonrpc\":\"2.0\",\"id\":8,\"method\":\"tools/call\",\"params\":{\"name\":\"twindesk_notify\",\"arguments\":{\"title\":\"Hi\"}}}", &stub).unwrap();
        assert!(notify_bad.contains("-32602"));
        let drop = handle_line("{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"twindesk_drop\",\"arguments\":{\"text\":\"hello\"}}}", &stub).unwrap();
        let v: Value = serde_json::from_str(&drop).unwrap();
        assert!(v["result"]["content"][0]["text"].as_str().unwrap().contains("/v1/drop"));
        // Missing text -> invalid params.
        let missing = handle_line("{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{\"name\":\"twindesk_clipboard\",\"arguments\":{}}}", &stub).unwrap();
        assert!(missing.contains("-32602"));
        let unknown = handle_line("{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{\"name\":\"nope\"}}", &stub).unwrap();
        assert!(unknown.contains("-32602"));
    }

    #[test]
    fn mcp_reports_api_errors_as_tool_errors() {
        let fail = |_m: &str, _p: &str, _b: Option<&str>| -> Result<(u16, String), String> { Err("offline".into()) };
        let r = handle_line("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"twindesk_peers\"}}", &fail).unwrap();
        let v: Value = serde_json::from_str(&r).unwrap();
        assert_eq!(v["result"]["isError"], true);
        assert!(v["result"]["content"][0]["text"].as_str().unwrap().contains("offline"));
        let denied = |_m: &str, _p: &str, _b: Option<&str>| -> Result<(u16, String), String> { Ok((401, "{\"ok\":false}".into())) };
        let r = handle_line("{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"twindesk_status\"}}", &denied).unwrap();
        let v: Value = serde_json::from_str(&r).unwrap();
        assert_eq!(v["result"]["isError"], true);
        // Bad JSON gets a parse error.
        let bad = handle_line("{ not json", &stub).unwrap();
        assert!(bad.contains("-32700"));
    }
}

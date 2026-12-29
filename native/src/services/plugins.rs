// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Plugin manifests: discovers <profile>/plugins/*.json and runs their actions.
// Declarative actions request a fixed set of safe effects (open_url, copy_text, drop_text, notify).
// A manifest may also ship a PowerShell script next to itself and reference it with a
// "powershell" action; such a script only runs after the user confirms it in the UI.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct PluginAction {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub value: String,
}

/// The only effects a plugin action may request. No shell, file or network access.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PluginEffect {
    OpenUrl(String),
    CopyText(String),
    DropText(String),
    Notify { title: String, body: String },
    /// Run a `.ps1` file stored next to the manifest (only after explicit confirmation in the UI).
    RunScript { name: String, script: PathBuf },
    /// Run a `.js` file stored next to the manifest in the pure-JavaScript Boa sandbox (only after confirmation).
    RunJs { name: String, script: PathBuf },
}

pub const ACTION_KINDS: &[(&str, &str)] = &[
    ("open_url", "Open an http/https link in the default browser"),
    ("copy_text", "Put text on the clipboard (and clipboard history)"),
    ("drop_text", "Send a Drop message to the connected computer"),
    ("notify", "Show an in-app notification and Windows toast"),
    ("powershell", "Run a PowerShell (.ps1) script stored next to the manifest (asks for confirmation first)"),
    ("javascript", "Run a sandboxed JavaScript (.js) script stored next to the manifest: pure JS with log() and notify(title, body) only — no files, network or shell (asks for confirmation first)"),
];

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct PluginManifest {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default = "d_true")]
    pub enabled: bool,
    #[serde(default)]
    pub actions: Vec<PluginAction>,
    /// Folder the manifest was read from; not part of the JSON file.
    #[serde(skip)]
    pub dir: Option<PathBuf>,
}

fn d_true() -> bool { true }

pub fn plugins_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("plugins")
}

/// Scan the plugins folder for valid JSON manifests, sorted by name.
pub fn scan(data_dir: &Path) -> Vec<PluginManifest> {
    let dir = plugins_dir(data_dir);
    let mut out: Vec<PluginManifest> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            if !path.extension().map(|e| e.eq_ignore_ascii_case("json")).unwrap_or(false) {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(&path) {
                if let Ok(mut m) = serde_json::from_str::<PluginManifest>(&text) {
                    if m.name.trim().is_empty() {
                        m.name = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "plugin".into());
                    }
                    m.dir = path.parent().map(|p| p.to_path_buf());
                    out.push(m);
                }
            }
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

/// Validate a plugin action and map it to a safe effect. Unknown kinds and empty values are rejected.
pub fn plan_action(action: &PluginAction) -> Result<PluginEffect, String> {
    let value = action.value.trim();
    let label = if action.label.trim().is_empty() { action.id.trim() } else { action.label.trim() };
    match action.kind.trim() {
        "open_url" => {
            if value.starts_with("http://") || value.starts_with("https://") {
                Ok(PluginEffect::OpenUrl(value.to_string()))
            } else {
                Err(format!("Action '{}': open_url needs an http:// or https:// URL", if label.is_empty() { "?" } else { label }))
            }
        }
        "copy_text" => {
            if value.is_empty() { Err(format!("Action '{}': copy_text needs a value", if label.is_empty() { "?" } else { label })) } else { Ok(PluginEffect::CopyText(value.to_string())) }
        }
        "drop_text" => {
            if value.is_empty() { Err(format!("Action '{}': drop_text needs a value", if label.is_empty() { "?" } else { label })) } else { Ok(PluginEffect::DropText(value.to_string())) }
        }
        "notify" => {
            let (title, body) = match value.split_once('|') {
                Some((t, b)) => (t.trim().to_string(), b.trim().to_string()),
                None => (if label.is_empty() { "Plugin".to_string() } else { label.to_string() }, value.to_string()),
            };
            if body.is_empty() { Err(format!("Action '{}': notify needs a message", if label.is_empty() { "?" } else { label })) } else { Ok(PluginEffect::Notify { title, body }) }
        }
        other => Err(format!("Action '{}': unsupported kind '{}' (allowed: open_url, copy_text, drop_text, notify)", if label.is_empty() { "?" } else { label }, other)),
    }
}

/// A script file name that stays inside the plugin folder: 1–64 chars, letters/digits/`-`/`_`/`.`, with the given extension.
pub fn valid_plugin_file(value: &str, ext: &str) -> bool {
    let v = value.trim();
    let suffix = format!(".{ext}");
    (3 + suffix.len()..=64).contains(&v.len())
        && v.to_ascii_lowercase().ends_with(&suffix)
        && !v.contains("..")
        && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
}

/// A PowerShell script file name (`.ps1`) that stays inside the plugin folder.
pub fn valid_script_name(value: &str) -> bool {
    valid_plugin_file(value, "ps1")
}

/// Plan an action with the manifest at hand: `powershell` resolves to a `.ps1` file next to the
/// manifest (and must exist); every other kind goes through `plan_action`.
pub fn plan_action_in(manifest: &PluginManifest, action: &PluginAction) -> Result<PluginEffect, String> {
    let label = action_label(action);
    let kind = action.kind.trim();
    if kind == "powershell" || kind == "javascript" {
        let ext = if kind == "powershell" { "ps1" } else { "js" };
        let value = action.value.trim();
        if !valid_plugin_file(value, ext) {
            return Err(format!("Action '{label}': {kind} needs a .{ext} file name next to the manifest (letters, digits, . _ -)"));
        }
        let dir = manifest.dir.clone().ok_or_else(|| format!("Action '{label}': the manifest folder is unknown"))?;
        let path = dir.join(value);
        if !path.is_file() {
            return Err(format!("Action '{label}': script '{value}' was not found next to the manifest"));
        }
        return Ok(if kind == "powershell" { PluginEffect::RunScript { name: label, script: path } } else { PluginEffect::RunJs { name: label, script: path } });
    }
    plan_action(action)
}

/// Result of running a JavaScript plugin: collected `log()` lines and `notify(title, body)` requests.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JsOutcome {
    pub output: String,
    pub notes: Vec<(String, String)>,
}

/// Largest JavaScript plugin file accepted (bytes).
pub const JS_MAX_BYTES: usize = 64 * 1024;
/// Loop iterations and recursion depth a JavaScript plugin may use before the engine stops it.
pub const JS_LOOP_LIMIT: u64 = 2_000_000;
pub const JS_RECURSION_LIMIT: usize = 256;

/// The whole host API of the JavaScript sandbox: `log(...)` and `notify(title, body)`.
const JS_PRELUDE: &str = r#"var __out = [];
function log() { var s = ''; for (var i = 0; i < arguments.length; i++) { s += (i ? ' ' : '') + String(arguments[i]); } __out.push(s); }
function notify(title, body) { __out.push('' + JSON.stringify([String(title), String(body)])); }
"#;

/// Run a `.js` plugin file in the Boa JavaScript sandbox.
pub fn run_js(script: &Path) -> Result<JsOutcome, String> {
    let code = std::fs::read_to_string(script).map_err(|e| format!("Could not read the script: {e}"))?;
    run_js_source(&code)
}

/// Run JavaScript source in a fresh Boa context. Only pure JavaScript built-ins plus `log` and
/// `notify` exist: no filesystem, network, timers, shell or host objects. Loop iterations and
/// recursion are capped so a runaway script stops with an error instead of hanging.
pub fn run_js_source(code: &str) -> Result<JsOutcome, String> {
    if code.len() > JS_MAX_BYTES {
        return Err(format!("JavaScript plugin is too large ({} KB, limit {} KB)", code.len() / 1024, JS_MAX_BYTES / 1024));
    }
    use boa_engine::{Context, Source};
    let mut ctx = Context::default();
    ctx.runtime_limits_mut().set_loop_iteration_limit(JS_LOOP_LIMIT);
    ctx.runtime_limits_mut().set_recursion_limit(JS_RECURSION_LIMIT);
    ctx.eval(Source::from_bytes(JS_PRELUDE)).map_err(|e| format!("sandbox init failed: {e}"))?;
    let wrapped = format!("(function(){{\n{code}\n}})();");
    ctx.eval(Source::from_bytes(wrapped.as_bytes())).map_err(|e| format!("{e}"))?;
    let val = ctx.eval(Source::from_bytes("JSON.stringify(__out)")).map_err(|e| format!("{e}"))?;
    let json = val.to_string(&mut ctx).map_err(|e| format!("{e}"))?.to_std_string_escaped();
    let items: Vec<String> = serde_json::from_str(&json).unwrap_or_default();
    let mut lines: Vec<String> = Vec::new();
    let mut notes: Vec<(String, String)> = Vec::new();
    for it in items {
        if let Some(rest) = it.strip_prefix('\u{1}') {
            if let Ok(pair) = serde_json::from_str::<Vec<String>>(rest) {
                if pair.len() == 2 {
                    notes.push((pair[0].chars().take(200).collect(), pair[1].chars().take(1000).collect()));
                }
            }
        } else {
            lines.push(it);
        }
    }
    let mut output = lines.join("\n");
    if output.chars().count() > 4000 {
        output = output.chars().take(4000).collect::<String>() + "…";
    }
    Ok(JsOutcome { output, notes })
}

/// Run a confirmed plugin script with Windows PowerShell and return its combined output
/// (stdout then stderr, trimmed and capped at 4000 characters).
pub fn run_script(script: &Path) -> Result<String, String> {
    let mut cmd = std::process::Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"]).arg(script);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.output().map_err(|e| format!("PowerShell could not run: {e}"))?;
    let mut text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string();
    if text.chars().count() > 4000 {
        text = text.chars().take(4000).collect::<String>() + "…";
    }
    if out.status.success() {
        Ok(text)
    } else {
        Err(if text.is_empty() { "Script failed".to_string() } else { text })
    }
}

/// Display label for an action (falls back to id, then kind).
pub fn action_label(a: &PluginAction) -> String {
    if !a.label.trim().is_empty() { a.label.trim().to_string() }
    else if !a.id.trim().is_empty() { a.id.trim().to_string() }
    else { a.kind.trim().to_string() }
}

/// Write an example manifest if the plugins folder has no manifests yet.
pub fn ensure_example(data_dir: &Path) -> Result<PathBuf, String> {
    let dir = plugins_dir(data_dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create plugins folder: {e}"))?;
    let path = dir.join("example.hello.json");
    if !path.exists() {
        let example = serde_json::json!({
            "name": "Example: Hello",
            "version": "0.1.0",
            "description": "Placeholder manifest showing the plugin format. Declarative actions need no code; a powershell action can run a .ps1 file and a javascript action a sandboxed .js file placed next to a manifest, each after you confirm it.",
            "author": "TwinDesk Native",
            "enabled": false,
            "actions": [
                {"id": "repo", "label": "Open the TwinDesk Native repo", "kind": "open_url", "value": "https://github.com/Astra123489/twindesk-native"},
                {"id": "hello", "label": "Copy a greeting", "kind": "copy_text", "value": "Hello from a TwinDesk Native plugin manifest"},
                {"id": "ping", "label": "Notify me", "kind": "notify", "value": "Plugin action|This notification came from a declarative plugin action."}
            ]
        });
        std::fs::write(&path, serde_json::to_string_pretty(&example).unwrap_or_default()).map_err(|e| format!("Could not write example manifest: {e}"))?;
    }
    Ok(path)
}

/// Find the manifest file for a plugin (by manifest name or file stem).
fn manifest_path(data_dir: &Path, name: &str) -> Option<PathBuf> {
    let dir = plugins_dir(data_dir);
    let rd = std::fs::read_dir(&dir).ok()?;
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_file() || !path.extension().map(|e| e.eq_ignore_ascii_case("json")).unwrap_or(false) {
            continue;
        }
        let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        if stem == name {
            return Some(path);
        }
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(m) = serde_json::from_str::<PluginManifest>(&text) {
                if m.name == name {
                    return Some(path);
                }
            }
        }
    }
    None
}

/// Toggle a plugin's enabled flag in its manifest file.
pub fn set_enabled(data_dir: &Path, name: &str, enabled: bool) -> Result<(), String> {
    let path = manifest_path(data_dir, name).ok_or_else(|| format!("No manifest found for plugin '{name}'"))?;
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let mut v: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("Invalid manifest JSON: {e}"))?;
    v["enabled"] = serde_json::Value::Bool(enabled);
    std::fs::write(&path, serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

/// Delete a plugin's manifest file (only files inside the plugins folder).
pub fn delete(data_dir: &Path, name: &str) -> Result<(), String> {
    let path = manifest_path(data_dir, name).ok_or_else(|| format!("No manifest found for plugin '{name}'"))?;
    std::fs::remove_file(&path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_reads_manifests_sorted_and_skips_bad_json() {
        let dir = std::env::temp_dir().join(format!("tdn-plugins-{}", crate::model::now_ms()));
        let pdir = plugins_dir(&dir);
        std::fs::create_dir_all(&pdir).unwrap();
        std::fs::write(pdir.join("b.json"), "{\"name\":\"Beta\",\"version\":\"1.0.0\",\"description\":\"B\",\"author\":\"x\",\"enabled\":true}").unwrap();
        std::fs::write(pdir.join("a.json"), "{\"version\":\"0.2.0\"}").unwrap();
        std::fs::write(pdir.join("broken.json"), "{ not json").unwrap();
        std::fs::write(pdir.join("notes.txt"), "ignored").unwrap();
        let list = scan(&dir);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "a"); // falls back to file stem
        assert!(list[0].enabled); // default true
        assert_eq!(list[1].name, "Beta");
        assert_eq!(list[1].version, "1.0.0");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn toggle_and_delete_manifest() {
        let dir = std::env::temp_dir().join(format!("tdn-plugins-tg-{}", crate::model::now_ms()));
        let pdir = plugins_dir(&dir);
        std::fs::create_dir_all(&pdir).unwrap();
        std::fs::write(pdir.join("hello.json"), "{\"name\":\"Hello\",\"version\":\"1.0.0\",\"enabled\":true}").unwrap();
        set_enabled(&dir, "Hello", false).unwrap();
        let list = scan(&dir);
        assert_eq!(list.len(), 1);
        assert!(!list[0].enabled);
        set_enabled(&dir, "Hello", true).unwrap();
        assert!(scan(&dir)[0].enabled);
        assert!(set_enabled(&dir, "missing", true).is_err());
        delete(&dir, "Hello").unwrap();
        assert!(scan(&dir).is_empty());
        assert!(delete(&dir, "Hello").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn manifest_parses_declarative_actions() {
        let m: PluginManifest = serde_json::from_str("{\"name\":\"Demo\",\"actions\":[{\"id\":\"a1\",\"label\":\"Open\",\"kind\":\"open_url\",\"value\":\"https://example.com\"}]}").unwrap();
        assert_eq!(m.actions.len(), 1);
        assert_eq!(action_label(&m.actions[0]), "Open");
        let empty: PluginManifest = serde_json::from_str("{\"name\":\"NoActions\"}").unwrap();
        assert!(empty.actions.is_empty());
    }

    #[test]
    fn plan_action_allows_only_safe_kinds() {
        let a = |kind: &str, value: &str| PluginAction { id: "x".into(), label: "Do".into(), kind: kind.into(), value: value.into() };
        assert_eq!(plan_action(&a("open_url", "https://example.com")), Ok(PluginEffect::OpenUrl("https://example.com".into())));
        assert_eq!(plan_action(&a("copy_text", "hello")), Ok(PluginEffect::CopyText("hello".into())));
        assert_eq!(plan_action(&a("drop_text", "to the other pc")), Ok(PluginEffect::DropText("to the other pc".into())));
        assert_eq!(plan_action(&a("notify", "Title|Body text")), Ok(PluginEffect::Notify { title: "Title".into(), body: "Body text".into() }));
        assert_eq!(plan_action(&a("notify", "Just a message")), Ok(PluginEffect::Notify { title: "Do".into(), body: "Just a message".into() }));
        // Rejections: unsafe URL schemes, empty values, shell/code kinds.
        assert!(plan_action(&a("open_url", "file:///C:/Windows/System32/calc.exe")).is_err());
        assert!(plan_action(&a("open_url", "javascript:alert(1)")).is_err());
        assert!(plan_action(&a("copy_text", "   ")).is_err());
        assert!(plan_action(&a("drop_text", "")).is_err());
        assert!(plan_action(&a("notify", "|")).is_err());
        assert!(plan_action(&a("exec", "calc.exe")).is_err());
        assert!(plan_action(&a("shell", "whoami")).is_err());
        assert_eq!(ACTION_KINDS.len(), 6);
        // powershell is never allowed through the manifest-less path.
        assert!(plan_action(&a("powershell", "hello.ps1")).is_err());
    }

    #[test]
    fn script_actions_need_a_ps1_next_to_the_manifest() {
        let dir = std::env::temp_dir().join(format!("tdn-plugins-sc-{}", crate::model::now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("hello.ps1"), "Write-Output 'hi'").unwrap();
        let m = PluginManifest { name: "Demo".into(), enabled: true, dir: Some(dir.clone()), ..Default::default() };
        let a = |kind: &str, value: &str| PluginAction { id: "s".into(), label: "Say hi".into(), kind: kind.into(), value: value.into() };
        match plan_action_in(&m, &a("powershell", "hello.ps1")) {
            Ok(PluginEffect::RunScript { name, script }) => {
                assert_eq!(name, "Say hi");
                assert_eq!(script, dir.join("hello.ps1"));
            }
            other => panic!("unexpected: {:?}", other),
        }
        // Rejections: traversal, absolute paths, wrong extension, missing file, unknown manifest folder.
        assert!(plan_action_in(&m, &a("powershell", "../evil.ps1")).is_err());
        assert!(plan_action_in(&m, &a("powershell", "C:\\Windows\\x.ps1")).is_err());
        assert!(plan_action_in(&m, &a("powershell", "hello.bat")).is_err());
        assert!(plan_action_in(&m, &a("powershell", "missing.ps1")).is_err());
        assert!(plan_action_in(&m, &a("powershell", "")).is_err());
        let homeless = PluginManifest { name: "NoDir".into(), ..Default::default() };
        assert!(plan_action_in(&homeless, &a("powershell", "hello.ps1")).is_err());
        // Other kinds still go through the declarative planner.
        assert_eq!(plan_action_in(&m, &a("copy_text", "x")), Ok(PluginEffect::CopyText("x".into())));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[test]
    fn javascript_actions_need_a_js_file_next_to_the_manifest() {
        let a = |kind: &str, value: &str| PluginAction { id: "x".into(), label: "Do".into(), kind: kind.into(), value: value.into() };
        let dir = std::env::temp_dir().join(format!("tdn-plugins-js-{}", crate::model::now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("hello.js"), "log('hi');").unwrap();
        let mut m = PluginManifest { name: "JS".into(), dir: Some(dir.clone()), ..Default::default() };
        match plan_action_in(&m, &a("javascript", "hello.js")) {
            Ok(PluginEffect::RunJs { name, script }) => {
                assert_eq!(name, "Do");
                assert_eq!(script, dir.join("hello.js"));
            }
            other => panic!("unexpected: {other:?}"),
        }
        assert!(plan_action_in(&m, &a("javascript", "../evil.js")).is_err());
        assert!(plan_action_in(&m, &a("javascript", "C:\\Windows\\x.js")).is_err());
        assert!(plan_action_in(&m, &a("javascript", "hello.ps1")).is_err());
        assert!(plan_action_in(&m, &a("javascript", "missing.js")).is_err());
        assert!(plan_action_in(&m, &a("javascript", "")).is_err());
        assert!(plan_action_in(&m, &a("javascript", "evil.js.exe")).is_err());
        // The manifest-less plugin cannot resolve scripts at all.
        m.dir = None;
        assert!(plan_action_in(&m, &a("javascript", "hello.js")).is_err());
        // A .js action is not accepted by the declarative-only planner.
        assert!(plan_action(&a("javascript", "hello.js")).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn javascript_sandbox_runs_logs_notifies_and_blocks_hosts() {
        // Pure JS works: log() collects lines, notify() becomes a notification request.
        let out = run_js_source("log('sum', 1 + 2); log('two'); notify('Hi', 'there'); var s = 0; for (var i = 0; i < 10; i++) s += i; log(s);").expect("js");
        assert_eq!(out.output, "sum 3\ntwo\n45");
        assert_eq!(out.notes, vec![("Hi".to_string(), "there".to_string())]);
        // No host objects exist: no require / fetch / process / file access.
        let out2 = run_js_source("log(typeof require, typeof fetch, typeof process, typeof XMLHttpRequest, typeof setTimeout, typeof Deno, typeof window, typeof importScripts);").expect("js");
        assert_eq!(out2.output, "undefined undefined undefined undefined undefined undefined undefined undefined");
        // Syntax errors and runtime errors come back as Err.
        assert!(run_js_source("function (").is_err());
        assert!(run_js_source("notify('x'); throw new Error('boom');").is_err());
        // A runaway loop is stopped by the engine's loop-iteration limit instead of hanging.
        let t0 = std::time::Instant::now();
        assert!(run_js_source("while (true) {}").is_err());
        assert!(t0.elapsed().as_secs() < 10, "loop limit took too long");
        // Oversized plugins are rejected up front.
        let big = "x".repeat(JS_MAX_BYTES + 10);
        assert!(run_js_source(&big).unwrap_err().contains("too large"));
        // A file missing on disk is reported cleanly.
        assert!(run_js(std::path::Path::new("Z:/definitely/missing/plugin.js")).is_err());
    }

    #[test]
    fn run_script_returns_output_and_errors() {
        let dir = std::env::temp_dir().join(format!("tdn-plugins-run-{}", crate::model::now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        let ok = dir.join("ok.ps1");
        std::fs::write(&ok, "Write-Output 'hello from plugin'").unwrap();
        let out = run_script(&ok).unwrap();
        assert!(out.contains("hello from plugin"), "out = {out}");
        let bad = dir.join("bad.ps1");
        std::fs::write(&bad, "Write-Error 'boom'; exit 1").unwrap();
        let err = run_script(&bad).unwrap_err();
        assert!(err.to_lowercase().contains("boom") || err.contains("Script failed"), "err = {err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn example_manifest_actions_are_valid() {
        let dir = std::env::temp_dir().join(format!("tdn-plugins-exv-{}", crate::model::now_ms()));
        ensure_example(&dir).unwrap();
        let list = scan(&dir);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].actions.len(), 3);
        for a in &list[0].actions {
            assert!(plan_action(a).is_ok(), "example action {:?} rejected", a);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ensure_example_creates_once() {
        let dir = std::env::temp_dir().join(format!("tdn-plugins-ex-{}", crate::model::now_ms()));
        let p = ensure_example(&dir).unwrap();
        assert!(p.exists());
        let first = std::fs::read_to_string(&p).unwrap();
        let _ = ensure_example(&dir).unwrap();
        assert_eq!(first, std::fs::read_to_string(&p).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

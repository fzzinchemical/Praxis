//! `cargo xtask vscode-smoke --shots <dir>`: screenshots of the chat panel in a showcase state,
//! in a dark and a light theme, so UI changes can be reviewed without a manual run.
//!
//! The showcase is a fixed list of the messages the extension posts to the webview
//! (`praxis-vscode/src/protocol.rs`), injected into the panel's frame. Nothing reaches the agent,
//! so the session the smoke test checks afterwards is unchanged.

use crate::smoke::{Cdp, FRAME, run_command};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// The reply of the slow turn the busy screenshot catches; distinct from the smoke reply, so the
/// restart check still needs a fresh answer.
const SLOW_REPLY: &str = "Done thinking";

pub(crate) struct Shots<'a> {
    pub dir: PathBuf,
    /// The isolated profile's `User/settings.json`, rewritten to switch themes.
    pub settings: PathBuf,
    pub server: &'a MockServer,
}

/// The user settings the smoke profile starts with: no welcome page, no chat side bar, and a
/// fixed theme, so screenshots are comparable between runs.
pub(crate) fn settings(theme: &str) -> String {
    json!({
        "workbench.colorTheme": theme,
        "workbench.startupEditor": "none",
        "workbench.secondarySideBar.defaultVisibility": "hidden",
        "chat.disableAIFeatures": true,
        "window.restoreWindows": "none",
        "workbench.tips.enabled": false,
        "security.workspace.trust.enabled": false,
        "update.mode": "none",
    })
    .to_string()
}

pub(crate) const DARK: &str = "Default Dark Modern";
const LIGHT: &str = "Default Light Modern";

pub(crate) async fn take(shots: &Shots<'_>, workbench: &mut Cdp, ui: &mut Cdp) -> Result<()> {
    fs::create_dir_all(&shots.dir)?;
    post(ui, &showcase()).await?;
    settle().await;
    for (theme, name) in [(DARK, "dark"), (LIGHT, "light")] {
        fs::write(&shots.settings, settings(theme))?;
        // VS Code watches the settings file; the webview gets the new theme variables a moment later.
        tokio::time::sleep(Duration::from_secs(2)).await;
        frame(ui, "document.getElementById('output').scrollTop = 0").await?;
        settle().await;
        shoot(workbench, &shots.dir, &format!("{name}-top")).await?;
        frame(
            ui,
            "(o => o.scrollTop = o.scrollHeight)(document.getElementById('output'))",
        )
        .await?;
        settle().await;
        shoot(workbench, &shots.dir, &format!("{name}-bottom")).await?;
        frame(ui, "document.querySelector('[data-open-change]')?.click()").await?;
        settle().await;
        shoot(workbench, &shots.dir, &format!("{name}-diff")).await?;
        frame(ui, "document.querySelector('[data-close-diff]')?.click()").await?;
        frame(
            ui,
            "(() => { const p = document.getElementById('prompt'); p.value = '/'; p.dispatchEvent(new Event('input')); p.focus(); })()",
        )
        .await?;
        settle().await;
        shoot(workbench, &shots.dir, &format!("{name}-commands")).await?;
        frame(
            ui,
            "(() => { const p = document.getElementById('prompt'); p.value = ''; p.dispatchEvent(new Event('input')); p.blur(); })()",
        )
        .await?;
    }
    narrow(workbench, &shots.dir).await?;
    busy(shots, workbench, ui).await?;
    fs::write(&shots.settings, settings(DARK))?;
    eprintln!("vscode-smoke: screenshots in {}", shots.dir.display());
    Ok(())
}

/// A real turn whose reply the fake server holds back, caught mid-turn: busy indicator, Stop and
/// the status bar while the agent works. Waits for the reply so the next step starts idle.
async fn busy(shots: &Shots<'_>, workbench: &mut Cdp, ui: &mut Cdp) -> Result<()> {
    let sse = format!(
        "data: {}\n\ndata: {}\n\ndata: [DONE]\n\n",
        json!({"choices": [{"delta": {"content": SLOW_REPLY}, "finish_reason": null}]}),
        json!({"choices": [{"delta": {}, "finish_reason": "stop"}]}),
    );
    // The showcase leaves a permission card open; end its turn so the prompt sends instead of queueing.
    post(ui, &[json!({"type": "done", "reason": "end_turn"})]).await?;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(sse, "text/event-stream")
                .set_delay(Duration::from_secs(6)),
        )
        .with_priority(1)
        .up_to_n_times(1)
        .mount(shots.server)
        .await;
    frame(
        ui,
        "(() => { document.getElementById('prompt').value = 'Run the tests again'; document.getElementById('prompt-form').requestSubmit(); })()",
    )
    .await?;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    // The Sessions view beside the chat shows the running session's green dot.
    run_command(workbench, "Focus on Sessions View").await?;
    tokio::time::sleep(Duration::from_millis(1000)).await;
    shoot(workbench, &shots.dir, "light-busy").await?;
    let until = Instant::now() + Duration::from_secs(30);
    loop {
        let shown = frame(ui, "document.getElementById('output').textContent").await?;
        if shown.as_str().is_some_and(|text| text.contains(SLOW_REPLY)) {
            return Ok(());
        }
        if Instant::now() >= until {
            bail!("the slow reply never rendered");
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

/// The window squeezed to a laptop half-screen, so the chat panel is as narrow as a docked side bar.
async fn narrow(workbench: &mut Cdp, dir: &Path) -> Result<()> {
    let size = json!({"width": 700, "height": 900, "deviceScaleFactor": 1, "mobile": false});
    workbench
        .call("Emulation.setDeviceMetricsOverride", size)
        .await?;
    tokio::time::sleep(Duration::from_secs(1)).await;
    let shot = shoot(workbench, dir, "light-narrow").await;
    workbench
        .call("Emulation.clearDeviceMetricsOverride", json!({}))
        .await?;
    shot
}

async fn settle() {
    tokio::time::sleep(Duration::from_millis(600)).await;
}

/// Runs `expression` with `document` bound to our UI document inside the webview host frame.
async fn frame(ui: &mut Cdp, expression: &str) -> Result<Value> {
    ui.eval(&format!("((document) => {expression})({FRAME})"))
        .await
}

/// Posts each message to the panel the way the extension does: a JSON string per message.
async fn post(ui: &mut Cdp, messages: &[Value]) -> Result<()> {
    let texts: Vec<String> = messages.iter().map(Value::to_string).collect();
    let script = format!(
        "(() => {{ const w = document.getElementById('active-frame')?.contentWindow ?? window; for (const m of {}) w.postMessage(m, '*'); }})()",
        json!(texts)
    );
    ui.eval(&script).await.map(drop)
}

/// Saves a PNG of the whole VS Code window, webview included.
async fn shoot(workbench: &mut Cdp, dir: &Path, name: &str) -> Result<()> {
    let shot = workbench
        .call("Page.captureScreenshot", json!({"format": "png"}))
        .await?;
    let data = shot["data"].as_str().context("screenshot had no data")?;
    let path = dir.join(format!("{name}.png"));
    fs::write(&path, base64_decode(data)?)?;
    eprintln!("vscode-smoke: wrote {}", path.display());
    Ok(())
}

/// Standard base64 with padding, as CDP returns it.
fn base64_decode(text: &str) -> Result<Vec<u8>> {
    let value = |byte: u8| -> Result<u32> {
        Ok(match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => bail!("not base64: {byte}"),
        }
        .into())
    };
    let bytes: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    for chunk in bytes.chunks(4) {
        let data: Vec<u8> = chunk.iter().copied().filter(|b| *b != b'=').collect();
        let mut bits = 0u32;
        for byte in &data {
            bits = bits << 6 | value(*byte)?;
        }
        bits <<= 6 * (4 - data.len() as u32);
        let count = data.len().saturating_sub(1);
        out.extend_from_slice(&bits.to_be_bytes()[1..1 + count]);
    }
    Ok(out)
}

/// One turn that exercises every block the transcript draws: prompt, markdown, each tool state,
/// an Edit diff, a subagent with a nested call, a permission card, chips and the status lines.
fn showcase() -> Vec<Value> {
    let gib = 1_073_741_824_u64;
    vec![
        json!({"type": "commands", "commands": [
            {"name": "review", "description": "Review the current diff for bugs and missing tests.", "source": "engineering"},
            {"name": "commit", "description": "Write a Conventional Commit for the staged changes.", "source": "engineering"},
            {"name": "deploy", "description": "Build and ship the release.", "source": "/home/u/.claude/skills"},
        ]}),
        json!({"type": "mcp_servers", "servers": [
            {"name": "filesystem", "status": "connected", "enabled": true},
            {"name": "wikipedia", "status": "connected", "enabled": true},
            {"name": "pdf-generator", "status": "failed", "enabled": true},
        ]}),
        json!({"type": "active", "path": "/work/src/parser.rs"}),
        json!({"type": "picked", "files": ["/work/tests/parse.rs"]}),
        json!({"type": "user", "text": "The parser test fails on empty input. Find the bug and fix it."}),
        json!({"type": "text", "text": "I'll read the parser first, then run the tests."}),
        json!({"type": "tool", "id": "r1", "title": "Read", "arg": "src/parser.rs", "status": "in_progress", "output": null}),
        json!({"type": "tool", "id": "r1", "title": "Read", "arg": "src/parser.rs", "status": "completed",
            "output": "1  pub fn parse(input: &str) -> Result<Ast> {\n2      let first = input.chars().next().unwrap();\n3      parse_from(first, input)\n4  }"}),
        json!({"type": "tool", "id": "e1", "title": "Edit", "arg": "src/parser.rs", "file": "src/parser.rs", "status": "completed",
            "output": "@@ -1,4 +1,6 @@\n pub fn parse(input: &str) -> Result<Ast> {\n-    let first = input.chars().next().unwrap();\n+    let Some(first) = input.chars().next() else {\n+        return Err(Error::Empty);\n+    };\n     parse_from(first, input)\n }"}),
        json!({"type": "tool", "id": "b1", "title": "Bash", "arg": "cargo test -p parser", "status": "failed",
            "output": "error[E0433]: failed to resolve: use of undeclared type `Error`\n --> src/parser.rs:3:20\n  |\n3 |         return Err(Error::Empty);\n  |                    ^^^^^ use of undeclared type `Error`"}),
        json!({"type": "tool", "id": "a1", "title": "Agent", "arg": "Find other unwrap() calls on user input", "subagent": "Explore", "status": "in_progress", "output": null}),
        json!({"type": "tool", "id": "g1", "title": "Grep", "arg": "unwrap()", "parent": "a1", "status": "completed", "output": "src/lexer.rs:42\nsrc/parser.rs:88"}),
        json!({"type": "subagent_usage", "id": "a1", "promptTokens": 12_400, "contextLength": 32_768}),
        json!({"type": "text", "text": "## Fix\n\nThe parser called `unwrap()` on the first character, so **empty input panicked** instead of returning an error.\n\n| File | Change |\n|---|---|\n| `src/parser.rs` | return `Error::Empty` |\n| `src/error.rs` | add the `Empty` variant |\n\n```rust\nlet Some(first) = input.chars().next() else {\n    return Err(Error::Empty);\n};\n```\n\n> The build failed because `Error` is not imported yet. I'll add the import and run the tests again.\n\n1. Import `crate::error::Error`\n2. Run `cargo test -p parser`"}),
        json!({"type": "notice", "text": "Done · 12.4 s · 3 tool calls · 41 tok/s"}),
        json!({"type": "permission", "id": 99, "title": "Bash cargo test -p parser", "options": [
            {"id": "allow_once", "name": "Allow once"},
            {"id": "allow_always", "name": "Always allow"},
            {"id": "reject_once", "name": "Reject"},
        ]}),
        json!({"type": "usage", "used": 14_200, "size": 32_768}),
        json!({"type": "resources", "ram": {"used": 21 * gib, "total": 62 * gib}, "vram": {"used": 13 * gib, "total": 16 * gib}}),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::{SinkExt, StreamExt};
    use tokio_tungstenite::tungstenite::Message;

    /// A DevTools stand-in: a screenshot is the PNG bytes "hi", every script answers with the slow
    /// reply already rendered. Records each method called.
    async fn fake_cdp() -> (String, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        let calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let seen = calls.clone();
        tokio::spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                let seen = seen.clone();
                tokio::spawn(async move {
                    let mut ws = tokio_tungstenite::accept_async(socket).await.unwrap();
                    while let Some(Ok(Message::Text(text))) = ws.next().await {
                        let request: Value = serde_json::from_str(&text).unwrap();
                        let method = request["method"].as_str().unwrap_or_default().to_owned();
                        let result = if method == "Page.captureScreenshot" {
                            json!({"data": "aGk="})
                        } else {
                            json!({"result": {"value": SLOW_REPLY}})
                        };
                        seen.lock().unwrap().push(method);
                        let reply = json!({"id": request["id"], "result": result});
                        ws.send(Message::text(reply.to_string())).await.unwrap();
                    }
                });
            }
        });
        (url, calls)
    }

    #[tokio::test]
    async fn take_saves_every_screenshot_and_restores_the_dark_theme() {
        let (url, calls) = fake_cdp().await;
        let server = MockServer::start().await;
        let dir = std::env::temp_dir().join(format!("shots-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let shots = Shots {
            dir: dir.join("out"),
            settings: dir.join("settings.json"),
            server: &server,
        };
        let mut workbench = Cdp::connect(&url).await.unwrap();
        let mut ui = Cdp::connect(&url).await.unwrap();
        take(&shots, &mut workbench, &mut ui).await.unwrap();
        for theme in ["dark", "light"] {
            for view in ["top", "bottom", "diff", "commands"] {
                let png = shots.dir.join(format!("{theme}-{view}.png"));
                assert_eq!(fs::read(&png).unwrap(), b"hi", "{}", png.display());
            }
        }
        for extra in ["light-narrow", "light-busy"] {
            assert!(shots.dir.join(format!("{extra}.png")).is_file(), "{extra}");
        }
        let settings: Value =
            serde_json::from_str(&fs::read_to_string(&shots.settings).unwrap()).unwrap();
        assert_eq!(settings["workbench.colorTheme"], DARK);
        let calls = calls.lock().unwrap();
        assert!(
            calls
                .iter()
                .any(|m| m == "Emulation.clearDeviceMetricsOverride")
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn base64_decodes_with_and_without_padding() {
        assert_eq!(base64_decode("aGk=").unwrap(), b"hi");
        assert_eq!(base64_decode("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(base64_decode("aGVsbG8h").unwrap(), b"hello!");
        assert_eq!(base64_decode("YQ==").unwrap(), b"a");
        assert!(base64_decode("a$==").is_err());
    }

    #[test]
    fn the_showcase_is_a_list_of_typed_panel_messages() {
        let messages = showcase();
        assert!(messages.iter().all(|m| m["type"].is_string()));
        for kind in ["user", "text", "tool", "permission", "usage", "resources"] {
            assert!(messages.iter().any(|m| m["type"] == kind), "{kind}");
        }
    }
}

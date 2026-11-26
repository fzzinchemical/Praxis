//! `cargo xtask cache-audit`: checks that each request sent across consecutive turns extends the
//! previous request's messages byte for byte, so llama.cpp can reuse its prompt cache (SPEC §7).
//! It runs the real agent against a fake LM Studio, so it never contacts a model.

use anyhow::{Result, ensure};
use praxis_core::agent::profile::ModelProfile;
use praxis_core::agent::{Agent, AgentConfig, AgentEvent, PermissionReply, system_prompt};
use praxis_core::context::compaction::DEFAULT_MASK_KEEP_TURNS;
use praxis_core::context::prefix::load_memory;
use praxis_core::permissions::Policy;
use praxis_core::provider::Provider;
use praxis_core::tools::ToolContext;
use serde_json::{Value, json};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

const MODEL: &str = "m";
const CONTEXT: u32 = 32768;

/// Index of the first message of `prev` that `next` does not repeat byte for byte, or `None` when
/// `next` starts with all of `prev`'s messages. Messages are compared after canonical serde_json
/// serialization. A body that is not JSON with a `messages` array diverges at message 0.
pub fn first_divergence(prev: &[u8], next: &[u8]) -> Option<usize> {
    let (Some(prev), Some(next)) = (messages(prev), messages(next)) else {
        return Some(0);
    };
    prev.iter()
        .zip(next.iter())
        .position(|(a, b)| a != b)
        .or_else(|| (next.len() < prev.len()).then_some(next.len()))
}

/// Each message of a request body, serialized canonically.
fn messages(body: &[u8]) -> Option<Vec<Vec<u8>>> {
    let value: Value = serde_json::from_slice(body).ok()?;
    value["messages"]
        .as_array()?
        .iter()
        .map(|message| serde_json::to_vec(message).ok())
        .collect()
}

/// Length of the raw bytes two bodies share, which is where llama.cpp's prompt reuse stops.
fn shared_bytes(prev: &[u8], next: &[u8]) -> usize {
    prev.iter().zip(next).take_while(|(a, b)| a == b).count()
}

/// One line per consecutive pair of requests, and whether every pair extends the last.
fn report(bodies: &[Vec<u8>]) -> (String, bool) {
    let mut text = format!("{} requests\n", bodies.len());
    let mut ok = true;
    for (i, pair) in bodies.windows(2).enumerate() {
        let (prev, next) = (&pair[0], &pair[1]);
        let shared = shared_bytes(prev, next);
        match first_divergence(prev, next) {
            None => {
                let _ = writeln!(
                    text,
                    "request {} -> {}: extends the last; every previous message identical (first raw byte difference at {shared})",
                    i + 1,
                    i + 2,
                );
            }
            Some(index) => {
                ok = false;
                let _ = writeln!(
                    text,
                    "request {} -> {}: DIVERGES at message {index}, first differing byte {shared} of {}",
                    i + 1,
                    i + 2,
                    prev.len()
                );
            }
        }
    }
    (text, ok)
}

/// Prints the report, and fails when a request does not extend the one before it.
pub async fn cache_audit() -> Result<()> {
    let bodies = capture().await?;
    let (text, ok) = report(&bodies);
    print!("{text}");
    ensure!(
        ok,
        "a request does not extend the previous request's messages"
    );
    Ok(())
}

/// Runs two user turns through the real agent and returns every request body, in order.
async fn capture() -> Result<Vec<Vec<u8>>> {
    let server = fake_server().await;
    let workspace = scratch_workspace()?;
    fs::create_dir_all(workspace.join(".git"))?;
    fs::write(workspace.join(".git/HEAD"), "ref: refs/heads/one\n")?;
    fs::write(workspace.join("notes.txt"), "hello\n")?;
    fs::write(workspace.join("AGENTS.md"), "Use tabs.\n")?;

    let memory = load_memory(&workspace, &workspace, None, None, &mut |_, _| false);
    let mut agent = Agent::new(
        Arc::new(Provider::new(&server.uri(), None)?),
        Arc::new(ToolContext::new(&workspace)?),
        AgentConfig {
            model: MODEL.into(),
            context_size: CONTEXT,
            system_prompt: system_prompt(),
            memory,
            user_memory: 0,
            // The audit makes no edit, so the done-gate never runs.
            check: None,
            scoped_rules: Vec::new(),
            mask_keep_turns: DEFAULT_MASK_KEEP_TURNS,
            masking: true,
            max_turn_requests: 50,
            profile: ModelProfile::default(),
            seed: None,
            policy: Policy::default(),
        },
    );

    run_turn(&mut agent, "read notes").await;
    // A fact changes between the turns, so the next user message carries a note about it.
    fs::write(workspace.join(".git/HEAD"), "ref: refs/heads/two\n")?;
    run_turn(&mut agent, "say hi again").await;

    let _ = fs::remove_dir_all(&workspace);
    let received = server.received_requests().await.unwrap_or_default();
    Ok(received.into_iter().map(|r| r.body).collect())
}

/// Drives one turn, approving any tool call as an eval does inside its sandbox.
async fn run_turn(agent: &mut Agent, prompt: &str) {
    let (tx, mut rx) = mpsc::channel(16);
    let turn = async move {
        agent
            .run_turn(prompt.to_owned(), &tx, CancellationToken::new())
            .await;
    };
    let drain = async {
        while let Some(event) = rx.recv().await {
            if let AgentEvent::PermissionRequest { respond, .. } = event {
                let _ = respond.send(PermissionReply::AllowOnce);
            }
        }
    };
    tokio::join!(turn, drain);
}

/// Replies in order: turn 1 thinks and calls Read, then answers; turn 2 answers briefly.
struct Script {
    bodies: Vec<String>,
    next: AtomicUsize,
}

impl Respond for Script {
    fn respond(&self, _: &Request) -> ResponseTemplate {
        let i = self.next.fetch_add(1, Ordering::SeqCst);
        let body = self
            .bodies
            .get(i)
            .or(self.bodies.last())
            .cloned()
            .unwrap_or_default();
        ResponseTemplate::new(200).set_body_raw(body, "text/event-stream")
    }
}

async fn fake_server() -> MockServer {
    let server = MockServer::start().await;
    let models = json!({"models": [{
        "key": MODEL, "type": "llm", "max_context_length": CONTEXT,
        "loaded_instances": [{"id": format!("{MODEL}:1"), "config": {"context_length": CONTEXT}}],
        "capabilities": {"trained_for_tool_use": true},
    }]});
    Mock::given(method("GET"))
        .and(path("/api/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(models))
        .mount(&server)
        .await;
    let script = Script {
        bodies: vec![
            sse(&[
                json!({"choices": [{"delta": {"reasoning_content": "I should read the notes."}, "finish_reason": null}]}),
                json!({"choices": [{"delta": {"content": "Reading the notes.", "tool_calls": [
                    {"index": 0, "id": "r1", "function": {"name": "Read", "arguments": "{\"file_path\":\"notes.txt\"}"}}
                ]}, "finish_reason": "tool_calls"}]}),
            ]),
            text_reply("The notes say hello."),
            text_reply("Hi again."),
        ],
        next: AtomicUsize::new(0),
    };
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .respond_with(script)
        .mount(&server)
        .await;
    server
}

fn sse(chunks: &[Value]) -> String {
    let mut body: String = chunks.iter().map(|c| format!("data: {c}\n\n")).collect();
    body.push_str("data: [DONE]\n\n");
    body
}

fn text_reply(text: &str) -> String {
    sse(&[
        json!({"choices": [{"delta": {"content": text}, "finish_reason": "stop"}]}),
        json!({"choices": [], "usage": {"prompt_tokens": 100, "completion_tokens": 4}}),
    ])
}

fn scratch_workspace() -> Result<PathBuf> {
    let path = std::env::temp_dir().join(format!("praxis-cache-audit-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path)?;
    Ok(Path::canonicalize(&path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(messages: &[&str]) -> Vec<u8> {
        let list: Vec<Value> = messages
            .iter()
            .map(|m| json!({"role": "user", "content": m}))
            .collect();
        serde_json::to_vec(&json!({"model": MODEL, "messages": list})).unwrap()
    }

    #[test]
    fn a_body_that_appends_messages_has_no_divergence() {
        assert_eq!(first_divergence(&body(&["a"]), &body(&["a", "b"])), None);
        assert_eq!(
            first_divergence(&body(&["a", "b"]), &body(&["a", "b"])),
            None
        );
    }

    #[test]
    fn the_first_changed_message_is_reported_by_index() {
        assert_eq!(
            first_divergence(&body(&["a", "b"]), &body(&["a", "x", "c"])),
            Some(1)
        );
        assert_eq!(first_divergence(&body(&["a"]), &body(&["x"])), Some(0));
    }

    #[test]
    fn a_dropped_message_diverges_where_the_list_ends() {
        assert_eq!(first_divergence(&body(&["a", "b"]), &body(&["a"])), Some(1));
    }

    #[test]
    fn changes_outside_messages_are_not_compared() {
        let prev =
            serde_json::to_vec(&json!({"model": "x", "messages": [{"role": "user"}]})).unwrap();
        let next = serde_json::to_vec(
            &json!({"model": "y", "messages": [{"role": "user"}, {"role": "user"}]}),
        )
        .unwrap();
        assert_eq!(first_divergence(&prev, &next), None);
    }

    #[test]
    fn a_body_that_is_not_a_request_diverges_at_zero() {
        assert_eq!(first_divergence(&body(&["a"]), b"not json"), Some(0));
    }

    #[test]
    fn the_report_lists_each_pair_and_fails_on_a_divergence() {
        let (text, ok) = report(&[body(&["a"]), body(&["a", "b"])]);
        assert!(ok, "{text}");
        assert!(text.contains("request 1 -> 2: extends the last"), "{text}");
        let (text, ok) = report(&[body(&["a"]), body(&["x"])]);
        assert!(!ok);
        assert!(text.contains("DIVERGES at message 0"), "{text}");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn cache_audit_run_passes_on_the_real_agent() {
        let bodies = capture().await.unwrap();
        // Turn 1 is two requests (the tool call, then the answer), turn 2 is one.
        assert_eq!(bodies.len(), 3);
        let (text, ok) = report(&bodies);
        assert!(ok, "{text}");
        // Reasoning is never stored in history, so turn 2 never sends it back.
        let sent = String::from_utf8_lossy(&bodies[2]);
        assert!(!sent.contains("I should read the notes"), "{sent}");
        // The fact change reaches the model in turn 2's user message.
        assert!(sent.contains("Branch: two"), "{sent}");
    }
}

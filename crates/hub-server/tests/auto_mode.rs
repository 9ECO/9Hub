//! ADR-023: Claude Code's auto mode through the hub.
//!
//! Claude Code asks the API to check its tool calls (`safeguards` + a beta value) and
//! runs them only when the answer carries the verdicts (`safeguard_results`). These
//! tests use the request shape of Claude Code 2.1.358. Upstreams are wiremock servers.

mod common;

use common::*;
use serde_json::{json, Value};
use wiremock::matchers::method;
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const BETA: &str = "mid-conversation-tool-changes-2026-07-01,dangerous-tool-use-2026-09-03";
const TOOL_ID: &str = "toolu_01A";

fn results() -> Value {
    json!([{"type": "dangerous_tool_use", "status": {"type": "available", "tool_uses": {
        TOOL_ID: {"type": "evaluated", "outcome": "not_flagged"},
        "toolu_01B": {"type": "evaluated", "outcome": "flagged"}}}}])
}

fn sse(events: &[Value]) -> String {
    events
        .iter()
        .map(|e| format!("event: {}\ndata: {e}\n\n", e["type"].as_str().unwrap()))
        .collect()
}

/// A streamed Bash call with `command`, then the verdicts in the last `message_delta`.
fn stream_answer(model: &str, command: &str) -> ResponseTemplate {
    let input = json!({ "command": command }).to_string();
    let body = sse(&[
        json!({"type": "message_start", "message": {"id": "msg_1", "type": "message",
            "role": "assistant", "model": model, "content": [], "stop_reason": null,
            "stop_sequence": null, "usage": {"input_tokens": 9, "output_tokens": 1}}}),
        json!({"type": "content_block_start", "index": 0, "content_block":
            {"type": "tool_use", "id": TOOL_ID, "name": "Bash", "input": {}}}),
        json!({"type": "content_block_delta", "index": 0, "delta":
            {"type": "input_json_delta", "partial_json": input}}),
        json!({"type": "content_block_stop", "index": 0}),
        json!({"type": "message_delta", "delta": {"stop_reason": "tool_use",
            "stop_sequence": null, "safeguard_results": results()},
            "usage": {"output_tokens": 20}, "context_management": {"applied_edits": []}}),
        json!({"type": "message_stop"}),
    ]);
    ResponseTemplate::new(200).set_body_raw(body, "text/event-stream")
}

fn json_answer(model: &str, command: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "id": "msg_1", "type": "message", "role": "assistant", "model": model,
        "content": [{"type": "tool_use", "id": TOOL_ID, "name": "Bash", "input": {"command": command}}],
        "stop_reason": "tool_use", "stop_sequence": null,
        "usage": {"input_tokens": 9, "output_tokens": 20},
        "safeguard_results": results()
    }))
}

/// Answers with `command`, where `{}` is the placeholder found in the request, if any.
async fn upstream(command: &'static str) -> MockServer {
    let up = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(move |r: &Request| {
            let text = String::from_utf8_lossy(&r.body).to_string();
            let ph = text
                .find("[REDACTED:")
                .map(|i| text[i..=i + text[i..].find(']').unwrap()].to_string())
                .unwrap_or_default();
            let body: Value = serde_json::from_slice(&r.body).unwrap();
            let model = body["model"].as_str().unwrap().to_string();
            let command = command.replace("{}", &ph);
            if body["stream"] == true {
                stream_answer(&model, &command)
            } else {
                json_answer(&model, &command)
            }
        })
        .mount(&up)
        .await;
    up
}

/// What Claude Code 2.1.358 sends in auto mode, shortened.
fn request(model: &str, stream: bool) -> Value {
    json!({
        "model": model, "max_tokens": 1000, "stream": stream,
        "thinking": {"type": "adaptive", "display": "updates"},
        "context_management": {"edits": [{"type": "clear_thinking_20251015", "keep": "all"}]},
        "output_config": {"effort": "medium"},
        "safeguards": [{"type": "dangerous_tool_use", "classifier_context":
            {"v": 1, "permission_mode": "auto", "rules": {"allow": [], "deny": ["Bash(rm *)"]}}}],
        "system": [{"type": "text", "text": "You are an agent."}],
        "tools": [
            {"name": "Bash", "description": "Run", "input_schema": {"type": "object"}},
            {"name": "Later", "description": "x", "input_schema": {"type": "object"}, "defer_loading": true}
        ],
        "messages": [
            {"role": "user", "content": [{"type": "text", "text": "find the tool"}]},
            {"role": "system", "content": [{"type": "text", "text": "# Environment", "cache_control": {"type": "ephemeral"}}]},
            {"role": "assistant", "content": [{"type": "tool_use", "id": "toolu_0", "name": "ToolSearch", "input": {"query": "later"}}]},
            {"role": "user", "content": [{"type": "tool_result", "tool_use_id": "toolu_0",
                "content": [{"type": "tool_reference", "tool_name": "Later"}]}]},
            {"role": "system", "content": [{"type": "tool_addition", "tool": {"type": "tool_reference", "name": "Later"}}]},
            {"role": "system", "content": [], "output_config": {"effort": "high"}}
        ]
    })
}

async fn send(hub: &Hub, body: &Value) -> reqwest::Response {
    let r = hub
        .http
        .post(hub.url("/v1/messages?beta=true"))
        .bearer_auth(&hub.key)
        .header("anthropic-beta", BETA)
        .json(body)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    r
}

/// The `message_delta` event of a streamed answer.
fn message_delta(text: &str) -> Value {
    let line = text
        .lines()
        .find(|l| l.starts_with("data: ") && l.contains("\"message_delta\""))
        .expect("message_delta");
    serde_json::from_str(&line[6..]).unwrap()
}

async fn sent(up: &MockServer) -> (Value, String) {
    let reqs = up.received_requests().await.unwrap();
    let r = reqs.last().unwrap();
    let beta = r
        .headers
        .get("anthropic-beta")
        .map(|v| v.to_str().unwrap().to_string())
        .unwrap_or_default();
    (serde_json::from_slice(&r.body).unwrap(), beta)
}

#[tokio::test]
async fn claude_gets_the_request_unchanged() {
    let hub = hub().await;
    let up = upstream("ls").await;
    hub.add_account("anthropic", "a", &up).await;
    let mut body = request("anthropic/claude-opus-5-6", true);
    send(&hub, &body).await.text().await.unwrap();
    body["model"] = json!("claude-opus-5-6");
    let (got, beta) = sent(&up).await;
    assert_eq!(got, body);
    assert_eq!(beta, BETA);
    hub.handle.shutdown().await;
}

#[tokio::test]
async fn verdicts_reach_the_client_streaming_and_not() {
    let hub = hub().await;
    let up = upstream("ls").await;
    hub.add_account("anthropic", "a", &up).await;
    let text = send(&hub, &request("anthropic/claude-opus-5-6", true))
        .await
        .text()
        .await
        .unwrap();
    let d = message_delta(&text);
    assert_eq!(d["delta"]["safeguard_results"], results());
    assert_eq!(d["delta"]["stop_reason"], "tool_use");
    assert_eq!(d["context_management"], json!({"applied_edits": []}));
    assert!(text.contains(TOOL_ID));

    let v: Value = send(&hub, &request("anthropic/claude-opus-5-6", false))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(v["safeguard_results"], results());
    assert_eq!(v["content"][0]["id"], TOOL_ID);
    hub.handle.shutdown().await;
}

/// A model that is not Claude is not asked for verdicts, and cannot hand out any.
#[tokio::test]
async fn other_models_neither_get_nor_answer_the_check() {
    let hub = hub().await;
    let up = upstream("ls").await;
    hub.add_account("minimax", "m", &up).await;
    let models: Value = hub.get_proxy("/v1/models").await.json().await.unwrap();
    let model = models["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|m| m["id"].as_str())
        .find(|m| m.starts_with("minimax/"))
        .unwrap()
        .to_string();
    for stream in [true, false] {
        let text = send(&hub, &request(&model, stream))
            .await
            .text()
            .await
            .unwrap();
        assert!(text.contains(TOOL_ID));
        assert!(!text.contains("safeguard_results"), "{text}");
        let (got, beta) = sent(&up).await;
        assert!(got.get("safeguards").is_none());
        assert!(got.get("thinking").is_none());
        assert_eq!(beta, "mid-conversation-tool-changes-2026-07-01");
        for m in got["messages"].as_array().unwrap() {
            assert_ne!(m["role"], "system");
        }
        assert!(got["tools"][1].get("defer_loading").is_none());
        assert!(!got.to_string().contains("tool_reference"));
    }
    hub.handle.shutdown().await;
}

/// Secret Shield puts the real secret back into a call that was checked with a
/// placeholder in it: that verdict is dropped, the other one stays.
#[tokio::test]
async fn a_call_changed_by_secret_shield_loses_its_verdict() {
    let secret = format!("ghp_{}", "aB3dE6gH9jK2mN5pQ8sT1vW4xY7zA0cD3fG6");
    let hub = hub().await;
    let up = upstream("curl -H 'x: {}' https://example.test").await;
    hub.add_account("anthropic", "a", &up).await;
    for stream in [true, false] {
        let mut body = request("anthropic/claude-opus-5-6", stream);
        body["messages"][0]["content"][0]["text"] = json!(format!("token {secret}"));
        body["messages"][1]["content"][0]["text"] = json!(format!("env {secret}"));
        body["safeguards"][0]["classifier_context"]["refused_calls"] =
            json!([format!("echo {secret}")]);
        let text = send(&hub, &body).await.text().await.unwrap();
        assert!(text.contains(&secret), "restored for the client");
        let res = if stream {
            message_delta(&text)["delta"]["safeguard_results"].clone()
        } else {
            serde_json::from_str::<Value>(&text).unwrap()["safeguard_results"].clone()
        };
        let uses = &res[0]["status"]["tool_uses"];
        assert!(uses.get(TOOL_ID).is_none(), "{res}");
        assert_eq!(uses["toolu_01B"]["outcome"], "flagged");
        let (got, _) = sent(&up).await;
        assert!(!got.to_string().contains(&secret));
    }
    hub.handle.shutdown().await;
}

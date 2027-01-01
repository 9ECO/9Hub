//! Anthropic Messages ⇄ IR.

use hub_ir::{
    ChatRequest, ChatResponse, ContentPart, ImageSource, Message, Role, StopReason, ThinkingConfig,
    Tool, ToolChoice, Usage, WireFormat,
};
use serde_json::{json, Map, Value};

use crate::util::{
    ensure_object, get_f32, get_str, get_u32, get_u64, merge_extra, short_id, stop_list,
};
use crate::{Result, TranslateError};

/// `max_tokens` is required by Anthropic; used when the client gave none.
pub const DEFAULT_MAX_TOKENS: u32 = 8192;

const KNOWN_FIELDS: &[&str] = &[
    "model",
    "system",
    "messages",
    "tools",
    "tool_choice",
    "max_tokens",
    "temperature",
    "top_p",
    "stop_sequences",
    "stream",
    "thinking",
];

// ---------------------------------------------------------------- request

pub(crate) fn decode_request(body: &Value) -> Result<ChatRequest> {
    let obj = body
        .as_object()
        .ok_or_else(|| TranslateError::Invalid("request body must be a JSON object".into()))?;
    let mut req = ChatRequest {
        model: get_str(obj.get("model")).unwrap_or_default().to_string(),
        ..Default::default()
    };
    req.system = match obj.get("system") {
        Some(Value::String(s)) if !s.is_empty() => vec![ContentPart::text(s.clone())],
        Some(Value::Array(blocks)) => blocks
            .iter()
            .filter_map(|b| {
                get_str(b.get("text"))
                    .map(|t| ContentPart::text(t).with_cache_control(cache_control_of(b)))
            })
            .collect(),
        _ => Vec::new(),
    };
    let msgs = obj
        .get("messages")
        .and_then(Value::as_array)
        .ok_or_else(|| TranslateError::Invalid("`messages` must be an array".into()))?;
    for m in msgs {
        let role = match get_str(m.get("role")) {
            Some("user") => Role::User,
            Some("assistant") => Role::Assistant,
            Some("system") => Role::System,
            other => {
                return Err(TranslateError::Invalid(format!(
                    "unknown message role `{}`",
                    other.unwrap_or("<missing>")
                )))
            }
        };
        req.messages.push(if role == Role::System {
            decode_system_message(m)
        } else {
            Message::new(role, decode_blocks(m.get("content")))
        });
    }
    if let Some(tools) = obj.get("tools").and_then(Value::as_array) {
        for t in tools {
            // Server tools (web_search, bash, ...) have no input_schema; the IR
            // cannot represent them, so they are skipped.
            let (Some(name), Some(schema)) = (get_str(t.get("name")), t.get("input_schema")) else {
                continue;
            };
            req.tools.push(Tool {
                name: name.to_string(),
                description: get_str(t.get("description")).map(str::to_string),
                input_schema: schema.clone(),
                cache_control: cache_control_of(t),
                extra: unknown_fields(t, &["name", "description", "input_schema", "cache_control"]),
            });
        }
    }
    req.tool_choice = obj
        .get("tool_choice")
        .and_then(|tc| match get_str(tc.get("type")) {
            Some("auto") => Some(ToolChoice::Auto),
            Some("any") => Some(ToolChoice::Any),
            Some("none") => Some(ToolChoice::None),
            Some("tool") => get_str(tc.get("name")).map(|n| ToolChoice::Tool {
                name: n.to_string(),
            }),
            _ => None,
        });
    req.max_tokens = get_u32(obj.get("max_tokens"));
    req.temperature = get_f32(obj.get("temperature"));
    req.top_p = get_f32(obj.get("top_p"));
    req.stop = stop_list(obj.get("stop_sequences"));
    req.stream = obj.get("stream").and_then(Value::as_bool).unwrap_or(false);
    req.thinking = obj.get("thinking").and_then(|t| {
        if get_str(t.get("type")) == Some("enabled") {
            get_u32(t.get("budget_tokens")).map(|budget_tokens| ThinkingConfig { budget_tokens })
        } else {
            None
        }
    });
    for (k, v) in obj {
        if !KNOWN_FIELDS.contains(&k.as_str()) {
            req.extra.insert(k.clone(), v.clone());
        }
    }
    // `adaptive` and newer modes have no IR form: kept verbatim for Claude models.
    if let Some(t) = obj.get("thinking").filter(|t| {
        !t.is_null() && !matches!(get_str(t.get("type")), None | Some("enabled" | "disabled"))
    }) {
        req.extra.insert("thinking".into(), t.clone());
    }
    Ok(req)
}

/// Whether `model` is a Claude model. Only those get the Anthropic fields 9Hub does
/// not model; other providers that speak this format may reject them.
pub(crate) fn is_claude(model: &str) -> bool {
    model.to_ascii_lowercase().contains("claude")
}

/// Fields of `v` that are not in `known`.
fn unknown_fields(v: &Value, known: &[&str]) -> Map<String, Value> {
    v.as_object()
        .into_iter()
        .flatten()
        .filter(|(k, _)| !known.contains(&k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

/// A `role: "system"` entry of `messages`. Blocks other than text (tool changes) are
/// kept verbatim, and so are its other fields (a per-turn `output_config`).
fn decode_system_message(m: &Value) -> Message {
    let content = match m.get("content") {
        Some(Value::Array(blocks)) => blocks
            .iter()
            .map(|b| {
                match get_str(b.get("type")) {
                    Some("text") => decode_block(b),
                    _ => None,
                }
                .unwrap_or_else(|| ContentPart::Raw { value: b.clone() })
            })
            .collect(),
        other => decode_blocks(other),
    };
    Message {
        role: Role::System,
        content,
        extra: unknown_fields(m, &["role", "content"]),
    }
}

/// A block's `cache_control`, kept verbatim (null/absent → None).
fn cache_control_of(b: &Value) -> Option<Value> {
    b.get("cache_control").filter(|c| !c.is_null()).cloned()
}

/// Insert `cache_control` into an encoded block when present.
fn put_cache_control(block: &mut Value, cc: &Option<Value>) {
    if let (Some(cc), Some(o)) = (cc, block.as_object_mut()) {
        o.insert("cache_control".into(), cc.clone());
    }
}

fn decode_image(b: &Value) -> Option<ContentPart> {
    let src = b.get("source")?;
    let source = match get_str(src.get("type")) {
        Some("base64") => ImageSource::Base64 {
            media_type: get_str(src.get("media_type"))
                .unwrap_or("image/png")
                .to_string(),
            data: get_str(src.get("data"))?.to_string(),
        },
        Some("url") => ImageSource::Url {
            url: get_str(src.get("url"))?.to_string(),
        },
        _ => return None,
    };
    Some(ContentPart::image(source))
}

/// Anthropic content: string or array of blocks.
pub(crate) fn decode_blocks(v: Option<&Value>) -> Vec<ContentPart> {
    match v {
        Some(Value::String(s)) => {
            if s.is_empty() {
                Vec::new()
            } else {
                vec![ContentPart::text(s.clone())]
            }
        }
        Some(Value::Array(blocks)) => blocks.iter().filter_map(decode_block).collect(),
        _ => Vec::new(),
    }
}

fn decode_block(b: &Value) -> Option<ContentPart> {
    let part = match get_str(b.get("type"))? {
        "text" => ContentPart::text(get_str(b.get("text"))?),
        "image" => decode_image(b)?,
        "tool_use" => ContentPart::tool_use(
            get_str(b.get("id"))?,
            get_str(b.get("name"))?,
            b.get("input").cloned().unwrap_or_else(|| json!({})),
        ),
        "tool_result" => ContentPart::tool_result(
            get_str(b.get("tool_use_id"))?,
            decode_blocks(b.get("content"))
                .into_iter()
                .filter(|p| {
                    matches!(
                        p,
                        ContentPart::Text { .. }
                            | ContentPart::Image { .. }
                            | ContentPart::Raw { .. }
                    )
                })
                .collect(),
            b.get("is_error").and_then(Value::as_bool).unwrap_or(false),
        ),
        "thinking" => {
            return Some(ContentPart::Thinking {
                text: get_str(b.get("thinking")).unwrap_or_default().to_string(),
                signature: get_str(b.get("signature"))
                    .filter(|s| !s.is_empty())
                    .map(str::to_string),
            })
        }
        "redacted_thinking" => {
            return Some(ContentPart::RedactedThinking {
                data: get_str(b.get("data"))?.to_string(),
            })
        }
        // Result of Claude Code's tool search: names tools sent with `defer_loading`.
        "tool_reference" => return Some(ContentPart::Raw { value: b.clone() }),
        // document, server tool blocks: not representable.
        _ => return None,
    };
    Some(part.with_cache_control(cache_control_of(b)))
}

/// Anthropic tool ids must match `^[a-zA-Z0-9_-]+$`.
fn sanitize_id(id: &str) -> String {
    let s: String = id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if s.is_empty() {
        "toolu_empty".into()
    } else {
        s
    }
}

fn encode_image(source: &ImageSource) -> Value {
    match source {
        ImageSource::Base64 { media_type, data } => json!({
            "type": "image",
            "source": {"type": "base64", "media_type": media_type, "data": data},
        }),
        ImageSource::Url { url } => json!({
            "type": "image",
            "source": {"type": "url", "url": url},
        }),
    }
}

/// `native`: the target is a Claude model, so verbatim blocks are kept.
fn encode_block(p: &ContentPart, native: bool) -> Option<Value> {
    let mut block = match p {
        ContentPart::Text { text, .. } => {
            if text.is_empty() {
                // Anthropic rejects empty text blocks (even with cache_control).
                return None;
            }
            json!({"type": "text", "text": text})
        }
        ContentPart::Image { source, .. } => encode_image(source),
        ContentPart::ToolUse {
            id, name, input, ..
        } => json!({
            "type": "tool_use",
            "id": sanitize_id(id),
            "name": name,
            "input": ensure_object(input),
        }),
        ContentPart::ToolResult {
            tool_use_id,
            content,
            is_error,
            ..
        } => {
            let mut b = Map::new();
            b.insert("type".into(), json!("tool_result"));
            b.insert("tool_use_id".into(), json!(sanitize_id(tool_use_id)));
            let inner: Vec<Value> = content
                .iter()
                .filter(|c| {
                    matches!(
                        c,
                        ContentPart::Text { .. }
                            | ContentPart::Image { .. }
                            | ContentPart::Raw { .. }
                    )
                })
                .filter_map(|c| encode_block(c, native))
                .collect();
            if !inner.is_empty() {
                b.insert("content".into(), Value::Array(inner));
            }
            if *is_error {
                b.insert("is_error".into(), json!(true));
            }
            Value::Object(b)
        }
        // Anthropic rejects thinking blocks without a valid signature
        // (e.g. reasoning produced by another provider).
        ContentPart::Thinking { text, signature } => {
            return signature
                .as_ref()
                .filter(|s| !s.is_empty())
                .map(|sig| json!({"type": "thinking", "thinking": text, "signature": sig}))
        }
        ContentPart::RedactedThinking { data } => {
            return Some(json!({"type": "redacted_thinking", "data": data}))
        }
        ContentPart::Raw { value } => return native.then(|| value.clone()),
    };
    // Prompt-caching breakpoints pass through as-is: the client already
    // obeys Anthropic's limit of 4 per request.
    put_cache_control(&mut block, &p.cache_control().cloned());
    Some(block)
}

pub(crate) fn encode_request(req: &ChatRequest, upstream_model: &str) -> Result<Value> {
    let mut body = Map::new();
    body.insert("model".into(), json!(upstream_model));

    // Encode, drop empty messages, merge consecutive same-role messages.
    let native = is_claude(upstream_model);
    let no_extra = Map::new();
    let mut merged: Vec<(Role, Vec<Value>, &Map<String, Value>)> = Vec::new();
    for m in &req.messages {
        // Only Claude models know mid-conversation system messages.
        let (role, extra) = match m.role {
            Role::System if !native => (Role::User, &no_extra),
            r => (r, &m.extra),
        };
        let blocks: Vec<Value> = m
            .content
            .iter()
            .filter_map(|p| encode_block(p, native))
            .collect();
        if blocks.is_empty() && extra.is_empty() {
            continue;
        }
        match merged.last_mut() {
            Some((prev, existing, _)) if *prev == role && role != Role::System => {
                existing.extend(blocks)
            }
            _ => merged.push((role, blocks, extra)),
        }
    }
    let messages: Vec<Value> = merged
        .into_iter()
        .map(|(role, blocks, extra)| {
            let blocks = if role == Role::User {
                // tool_result blocks must come first in a user message.
                let (mut results, others): (Vec<Value>, Vec<Value>) = blocks
                    .into_iter()
                    .partition(|b| get_str(b.get("type")) == Some("tool_result"));
                results.extend(others);
                results
            } else {
                blocks
            };
            let role = match role {
                Role::User => "user",
                Role::Assistant => "assistant",
                Role::System => "system",
            };
            let mut m = extra.clone();
            m.insert("role".into(), json!(role));
            m.insert("content".into(), Value::Array(blocks));
            Value::Object(m)
        })
        .collect();

    if !req.system.is_empty() {
        let sys: Vec<Value> = req
            .system
            .iter()
            .filter_map(|p| match p {
                ContentPart::Text {
                    text,
                    cache_control,
                } if !text.is_empty() => {
                    let mut b = json!({"type": "text", "text": text});
                    put_cache_control(&mut b, cache_control);
                    Some(b)
                }
                _ => None,
            })
            .collect();
        if !sys.is_empty() {
            body.insert("system".into(), Value::Array(sys));
        }
    }
    body.insert("messages".into(), Value::Array(messages));

    let mut max_tokens = req.max_tokens.unwrap_or(DEFAULT_MAX_TOKENS);
    let mut thinking_budget = req.thinking.as_ref().map(|t| t.budget_tokens.max(1024));
    if let Some(b) = thinking_budget {
        if b >= max_tokens {
            if req.max_tokens.is_none() {
                max_tokens = b + DEFAULT_MAX_TOKENS;
            } else if max_tokens > 1024 + 256 {
                thinking_budget = Some(max_tokens - 256);
            } else {
                // Too little room for the minimum thinking budget.
                thinking_budget = None;
            }
        }
    }
    body.insert("max_tokens".into(), json!(max_tokens));
    if let Some(b) = thinking_budget {
        body.insert(
            "thinking".into(),
            json!({"type": "enabled", "budget_tokens": b}),
        );
    } else {
        // Sampling params are not allowed together with extended thinking.
        if let Some(t) = req.temperature {
            body.insert("temperature".into(), crate::util::f32_json(t));
        }
        if let Some(p) = req.top_p {
            body.insert("top_p".into(), crate::util::f32_json(p));
        }
    }
    if !req.stop.is_empty() {
        body.insert("stop_sequences".into(), json!(req.stop));
    }
    if req.stream {
        body.insert("stream".into(), json!(true));
    }
    if !req.tools.is_empty() {
        let tools: Vec<Value> = req
            .tools
            .iter()
            .map(|t| {
                let mut o = if native { t.extra.clone() } else { Map::new() };
                o.insert("name".into(), json!(t.name));
                if let Some(d) = &t.description {
                    o.insert("description".into(), json!(d));
                }
                o.insert("input_schema".into(), t.input_schema.clone());
                if let Some(cc) = &t.cache_control {
                    o.insert("cache_control".into(), cc.clone());
                }
                Value::Object(o)
            })
            .collect();
        body.insert("tools".into(), Value::Array(tools));
        if let Some(tc) = &req.tool_choice {
            let v = match tc {
                ToolChoice::Auto => json!({"type": "auto"}),
                ToolChoice::None => json!({"type": "none"}),
                // Forced tool use is incompatible with extended thinking.
                ToolChoice::Any | ToolChoice::Tool { .. } if thinking_budget.is_some() => {
                    json!({"type": "auto"})
                }
                ToolChoice::Any => json!({"type": "any"}),
                ToolChoice::Tool { name } => json!({"type": "tool", "name": name}),
            };
            body.insert("tool_choice".into(), v);
        }
    }
    merge_extra(&mut body, req, WireFormat::AnthropicMessages);
    if !native {
        // Other providers on this wire do not know `adaptive` thinking, and
        // `safeguards` (paths, permission rules) is meant for Anthropic's check only.
        body.remove("safeguards");
        if thinking_budget.is_none() {
            body.remove("thinking");
        }
    }
    Ok(Value::Object(body))
}

// --------------------------------------------------------------- response

pub(crate) fn map_stop_reason(s: &str) -> StopReason {
    match s {
        "max_tokens" | "model_context_window_exceeded" => StopReason::MaxTokens,
        "stop_sequence" => StopReason::StopSequence,
        "tool_use" => StopReason::ToolUse,
        "refusal" => StopReason::ContentFilter,
        _ => StopReason::EndTurn,
    }
}

pub(crate) fn stop_reason_str(r: StopReason) -> &'static str {
    match r {
        StopReason::EndTurn | StopReason::Error => "end_turn",
        StopReason::MaxTokens => "max_tokens",
        StopReason::StopSequence => "stop_sequence",
        StopReason::ToolUse => "tool_use",
        StopReason::ContentFilter => "refusal",
    }
}

pub(crate) fn decode_usage(u: &Value) -> Usage {
    Usage {
        input_tokens: get_u64(u.get("input_tokens")),
        output_tokens: get_u64(u.get("output_tokens")),
        cache_read_tokens: get_u64(u.get("cache_read_input_tokens")),
        cache_write_tokens: get_u64(u.get("cache_creation_input_tokens")),
    }
}

pub(crate) fn encode_usage(u: &Usage) -> Value {
    json!({
        "input_tokens": u.input_tokens,
        "output_tokens": u.output_tokens,
        "cache_creation_input_tokens": u.cache_write_tokens,
        "cache_read_input_tokens": u.cache_read_tokens,
    })
}

pub(crate) fn decode_response(body: &Value) -> Result<ChatResponse> {
    let content = decode_blocks(body.get("content"));
    Ok(ChatResponse {
        id: get_str(body.get("id"))
            .map(str::to_string)
            .unwrap_or_else(|| format!("msg_{}", short_id())),
        model: get_str(body.get("model")).unwrap_or_default().to_string(),
        content,
        stop_reason: map_stop_reason(get_str(body.get("stop_reason")).unwrap_or("end_turn")),
        usage: body.get("usage").map(decode_usage).unwrap_or_default(),
        extra: unknown_fields(
            body,
            &[
                "id",
                "type",
                "role",
                "model",
                "content",
                "stop_reason",
                "stop_sequence",
                "usage",
            ],
        ),
    })
}

pub(crate) fn encode_response(resp: &ChatResponse) -> Value {
    let content: Vec<Value> = resp
        .content
        .iter()
        .filter_map(|p| match p {
            // In a response, unsigned thinking is still useful to show.
            ContentPart::Thinking { text, signature } => Some(json!({
                "type": "thinking",
                "thinking": text,
                "signature": signature.clone().unwrap_or_default(),
            })),
            other => encode_block(other, false),
        })
        .collect();
    let mut body = json!({
        "id": resp.id,
        "type": "message",
        "role": "assistant",
        "model": resp.model,
        "content": content,
        "stop_reason": stop_reason_str(resp.stop_reason),
        "stop_sequence": null,
        "usage": encode_usage(&resp.usage),
    });
    if let Some(o) = body.as_object_mut() {
        for (k, v) in &resp.extra {
            o.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }
    body
}

/// Fields of a `message_delta` event that the IR does not model: `(inside delta, next to it)`.
pub(crate) fn message_delta_extra(v: &Value) -> (Map<String, Value>, Map<String, Value>) {
    (
        v.get("delta")
            .map(|d| unknown_fields(d, &["stop_reason", "stop_sequence"]))
            .unwrap_or_default(),
        unknown_fields(v, &["type", "delta", "usage"]),
    )
}

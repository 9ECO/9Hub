# ADR-023: Claude Code auto mode through the hub

**Status:** Accepted · **Date:** 2027-01-01 · **Feature:** auto-mode
**Builds on:** ADR-014 (tool-call recovery), ADR-015 (Secret Shield), ADR-018 (append-only history)

## Context
In auto mode Claude Code asks the API to check each risky tool call. The request carries a
`safeguards` field and the `dangerous-tool-use-2026-09-03` beta value; the answer carries
`safeguard_results` (in the `delta` of the last `message_delta`, or at the top level without
streaming) with a verdict per tool-call id. Claude Code's own fallback check ends on
**16 February 2027, 18:00 UTC**. After that, a gateway that loses these fields means prompts or denials.

Sources: [gateway compatibility guide](https://code.claude.com/docs/en/llm-gateway-protocol),
[when the fallback ends](https://code.claude.com/docs/en/auto-mode-classifier-billing),
[changelog](https://claude.com/changelog/auto-mode-changes-february-16).

Measured with Claude Code 2.1.358 against a fake Anthropic API, v0.4.0 failed already:

1. `safeguard_results` was dropped from every answer, so Claude Code refused to run the command.
2. Claude Code sends `role: "system"` entries inside `messages`. The hub answered 400
   (`unknown message role`), after which Claude Code turned its optional API features off.
3. `thinking: {type: "adaptive"}`, `defer_loading` and `tool_reference` were dropped.

## Decision
- The IR keeps what it does not model: `Role::System`, `Message::extra`, `Tool::extra`,
  `ContentPart::Raw`, `ChatResponse::extra` and `StreamEvent::MessageExtra`.
- **Only Claude models** (model id contains `claude`) get these fields and may answer with them.
  Other providers on the Anthropic wire (MiniMax, Moonshot, Z.ai, …) may reject them, and
  `safeguards` holds local paths and permission rules meant for Anthropic's check. For every other
  target a system entry becomes user text, as Claude Code itself does when it is refused.
- The hub **never creates a verdict**. A tool call made by tool-call recovery has none.
- **Secret Shield voids the verdict of a call it changes.** The API checked
  `curl -H "…[REDACTED:…]"`; after restore another command would run. Claude Code denies a call
  without a verdict, which is the safe result. Secrets in `safeguards` are masked with the same
  placeholders as the conversation.
- While the upstream sends only `ping`, the client gets a `ping`, so a long check does not trip
  Claude Code's idle timeout.

## Consequences
- Auto mode works on Claude models through the hub. On other models (also when a profile falls back
  to one) there is no check: Claude Code asks or denies.
- A command that contains a masked secret is denied in auto mode. Use another permission mode for it.
- The bytes of `tools` and `messages` sent to Claude change with this release. A conversation
  continued across the upgrade can be refused once ("bound to a different conversation"); Claude
  Code then retries without the earlier thinking.
- Still dropped, as before: server tools and their result blocks, `document` blocks.
- Verified with the real Claude Code client and a fake API. `scripts/smoke-auto-mode.sh` is the
  check against the real API and needs a key.

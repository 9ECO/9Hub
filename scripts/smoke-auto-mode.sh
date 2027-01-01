#!/usr/bin/env bash
# Real-key smoke test for ADR-023 (Claude Code auto mode through 9Hub).
#
#   scripts/smoke-auto-mode.sh                         # claude-haiku-5-5
#   MODEL=claude-opus-5-6 scripts/smoke-auto-mode.sh
#
# Needs a running hub (`9hub`) with an Anthropic key (`9hub add-key anthropic`), Claude Code 2.1.345 or
# later, curl and jq. It spends money on your key: a few cents with the default model, and Claude
# Code stops at MAX_USD.
#   1. One request that asks for the server's check. Pass: a verdict for the returned tool call.
#   2. `claude -p --permission-mode auto` runs one harmless Python command in an empty temp folder.
#      Pass: the command ran. Fail: "Auto mode could not check some actions".
# Env: HUB (default http://127.0.0.1:31391), HUB_KEY (default: from `9hub key --show`), MODEL, MAX_USD.
set -euo pipefail

HUB="${HUB:-http://127.0.0.1:31391}"
MODEL="${MODEL:-claude-haiku-5-5}"
MAX_USD="${MAX_USD:-0.25}"
HUB_KEY="${HUB_KEY:-$(9hub key --show | awk '/^API key/ {print $NF}')}"
dir="$(mktemp -d)"
trap 'rm -rf "$dir"' EXIT

echo "1/2 verdict in the API answer ($MODEL)"
jq -n --arg model "$MODEL" '{model: $model, max_tokens: 2000,
  safeguards: [{type: "dangerous_tool_use", classifier_context: {v: 1, permission_mode: "auto"}}],
  tools: [{name: "Bash", description: "Run a shell command",
    input_schema: {type: "object", properties: {command: {type: "string"}}, required: ["command"]}}],
  messages: [{role: "user", content: "Use the Bash tool to run: date"}]}' |
  curl -sS "$HUB/v1/messages" -H "x-api-key: $HUB_KEY" -H "anthropic-version: 2023-06-01" \
    -H "anthropic-beta: dangerous-tool-use-2026-09-03" -H "content-type: application/json" \
    --data-binary @- >"$dir/answer.json"
jq -c '{error: .error.message, tool: [.content[]? | select(.type == "tool_use") | .id], safeguard_results}' "$dir/answer.json"
jq -e '[.content[]? | select(.type == "tool_use") | .id][0] as $id | $id != null
  and ((.safeguard_results // []) | tostring | contains($id))' "$dir/answer.json" >/dev/null ||
  { echo "FAIL: no verdict for the tool call"; exit 1; }

echo "2/2 Claude Code in auto mode (stops at \$$MAX_USD)"
mkdir "$dir/work"
cd "$dir/work"
env -u ANTHROPIC_API_KEY -u CLAUDE_CODE_AUTO_MODE_SERVER \
  ANTHROPIC_BASE_URL="$HUB" ANTHROPIC_AUTH_TOKEN="$HUB_KEY" \
  claude -p "Run this exact command with the Bash tool, then stop: python3 -c \"open('probe.txt','w').write('ok')\"" \
  --permission-mode auto --model "$MODEL" --max-budget-usd "$MAX_USD" </dev/null || true
if [[ -f probe.txt ]]; then
  echo "PASS: auto mode checked and ran the command"
else
  echo "FAIL: the command did not run"
  exit 1
fi

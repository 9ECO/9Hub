<p align="center">
  <img src="https://raw.githubusercontent.com/9eco/9hub/main/docs/images/brand/logo-b-lockup-light-bg.png" alt="9Hub" width="320">
</p>

<p align="center"><b>The AI router you can actually run at work.</b><br>
One local endpoint for Claude Code, Codex, Cline, OpenCode and every other AI coding tool.</p>

<p align="center">
  <a href="https://github.com/9eco/9hub">GitHub</a> ·
  <a href="https://github.com/9eco/9hub/blob/main/docs/getting-started.md">Getting started</a> ·
  <a href="https://github.com/9eco/9hub/blob/main/docs/clients.md">Supported tools</a> ·
  <a href="https://github.com/9eco/9hub/issues">Issues</a>
</p>

## Quick start

```bash
npx 9hub               # try it: starts the hub and opens the web app
npm install -g 9hub    # keep it: from then on, just type 9hub
```

The web app opens in your browser at `http://127.0.0.1:31391`, already signed in. Then:

1. **Add a key** for any provider (Anthropic, OpenAI, Gemini, OpenRouter, DeepSeek, or a free tier).
2. **Connect a tool** with one click, or in the terminal: `9hub connect claude-code`.
3. **Work as usual.** Every request shows up live, with its cost and the reason it was routed there.

![9Hub web app: tools on the left, providers on the right, cost and savings on top (sample data)](https://raw.githubusercontent.com/9eco/9hub/main/docs/images/overview.png)

## Why 9Hub

| The problem | What 9Hub does |
|---|---|
| Every tool needs its own key, URL and config file | Connects a tool with one command, with a backup, and puts everything back with `9hub disconnect` |
| One rate limit and your agent stops | Falls back to the next key, provider or tier before your tool notices |
| "Why did it use *that* model?" | Records the routing reason for every request |
| Agents paste huge diffs and logs into context | **Squeeze** compresses noisy tool output before it is sent. It never touches file reads |
| No idea what you spend | Tracks tokens, cost and savings per request, with daily budgets per tier |
| Agents that loop and burn tokens | **Runaway Guard** warns, then blocks repeated identical turns |
| Secrets leaking into prompts | **Secret Shield** masks API keys before a request leaves your machine |

## Pick a strategy, not a model

Send one of these names as the model, or let `9hub connect` set it for you:

| Model name | What you get |
|---|---|
| `hub/best` | The strongest models first |
| `hub/balanced` | Strong mid-size models, then cheap ones, then local (the default) |
| `hub/cheap` | The cheapest capable models first, then local |
| `hub/free` | Official free tiers only, then local |

You can edit these profiles, add your own, or ask for a concrete model such as
`anthropic/claude-sonnet-5-6`.

## Works with your tools

- **Connected automatically:** Claude Code, Codex CLI, OpenCode, Qwen Code, Factory Droid, DeepSeek Harness, Zed, Goose, Aider
- **Guided setup:** Cline, Roo Code, Kilo Code, Continue, Crush
- **Anything else** that speaks OpenAI Chat Completions, OpenAI Responses or Anthropic Messages

Cursor is not supported: it calls custom endpoints from its own servers, which cannot reach your
computer.

**118 providers**, including Anthropic, OpenAI, Google Gemini, OpenRouter, DeepSeek, Groq, Cerebras,
NVIDIA, Mistral, xAI, and local models through Ollama.
[Full list](https://github.com/9eco/9hub#providers).

## Commands

| Command | What it does |
|---|---|
| `9hub` | Open the web app; starts the hub in the background if needed |
| `9hub stop` | Stop the hub |
| `9hub add-key <provider>` | Add a provider key (read from stdin, never from the command line) |
| `9hub connect <tool>` / `9hub disconnect <tool>` | Point a tool at 9Hub, or undo it |
| `9hub clients` | List tools: detected, connected, automatic or guided |
| `9hub status` | Today's requests, cost and savings |
| `9hub doctor` | Check the setup |
| `9hub serve` | Run the router in this terminal, for services and containers |

## Private by design

- Runs on your computer and listens on `127.0.0.1` only, unless you turn on public access.
- Provider keys are kept in your operating system's keychain.
- There is no 9Hub server in the middle: requests go straight to the providers you choose.

## Platforms

Prebuilt binaries for macOS (Apple Silicon, Intel), Linux with glibc (x64, arm64) and Windows (x64,
and Arm through emulation). The package runs no install scripts. Node 18 or newer is needed only for the
npm launcher; 9Hub itself is a single Rust binary.

No Node.js, or want Docker, Homebrew or a team server?
[Other ways to install](https://github.com/9eco/9hub#1-install).

On Windows, run `9hub stop` before you update.

## Links

[Documentation](https://github.com/9eco/9hub/tree/main/docs) ·
[Changelog](https://github.com/9eco/9hub/blob/main/CHANGELOG.md) ·
[Report a bug](https://github.com/9eco/9hub/issues) ·
[MIT license](https://github.com/9eco/9hub/blob/main/LICENSE)

9Hub is developed by the [9ECO](https://github.com/9eco) team, with contributions from the open-source
community. It is early software: expect rough edges and possible config changes before 1.0.

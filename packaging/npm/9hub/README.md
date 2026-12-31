# 9Hub

One local endpoint for every AI coding tool: Claude Code, Codex, Cline, OpenCode and more, with
fallback across 118 providers, explainable routing and cost tracking. Free and open source (MIT),
runs on your computer.

```bash
npx 9hub               # try it: starts the hub and opens the web app
npm install -g 9hub    # keep it: then just run `9hub`
```

```bash
9hub                       # open the web app (http://127.0.0.1:31391)
9hub connect claude-code   # point a coding tool at 9Hub (reversible)
9hub stop                  # stop the hub
```

This package contains prebuilt binaries for macOS (Intel, Apple Silicon), Linux with glibc (x64,
arm64) and Windows (x64). It runs no install scripts.

Documentation, source and issues: https://github.com/9eco/9hub

# 9eco/homebrew-tap

Homebrew tap for [9Hub](https://github.com/9eco/9hub), the local AI router for
Claude Code, Codex, Cursor, Cline, OpenCode and other coding agents.

## Install

```bash
brew install 9eco/tap/9hub
```

This works on macOS (Apple Silicon and Intel) and on Linux (x86_64 and aarch64) with Homebrew.
It installs the prebuilt `9hub` command from the
[GitHub release](https://github.com/9eco/9hub/releases), checked against the
release's SHA-256 sums. The web dashboard is built into the binary.

The formula's name is `ninehub` (Homebrew class names cannot start with a digit). `9hub` is
an alias, so both `9eco/tap/9hub` and `9eco/tap/ninehub` work.

Homebrew 6 asks you to trust third-party taps. Installing by the full name above trusts this one
formula. To use the short name (`brew upgrade ninehub`, `brew services start ninehub`):

```bash
brew trust --formula 9eco/tap/ninehub
```

## Run

```bash
9hub serve                     # dashboard at http://127.0.0.1:31391/
brew services start ninehub    # or: run in the background and start at login
9hub doctor                    # check the setup
```

`brew services` logs go to `$(brew --prefix)/var/log/9hub.log`.

## Update

```bash
brew update && brew upgrade ninehub
```

## Desktop app

There is no cask for the desktop app yet. The app is not signed or notarized by Apple, and Homebrew
does not accept casks that fail macOS Gatekeeper checks. Download the `.dmg` from the
[release page](https://github.com/9eco/9hub/releases) instead, or use the CLI and
open the dashboard in your browser.

## Maintenance

`Formula/ninehub.rb` is generated. The 9Hub release workflow renders it from
`packaging/homebrew/ninehub.rb.in` with `scripts/update-homebrew-formula.sh` and pushes it here
when a release is published. Do not edit it by hand.

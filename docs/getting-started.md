# Getting started

From install to your first routed request in about two minutes.

## 1. Install

**npm** (Node 18 or newer; macOS, Windows, Linux with glibc):

```bash
npx 9hub               # try it without installing
npm install -g 9hub    # install or update the 9hub command
```

**Installer** (no Node needed). It installs for your user only, checks the download's SHA-256 sum and
adds `9hub` to your `PATH`. Run it again to update.

```bash
# macOS and Linux
curl -fsSL https://raw.githubusercontent.com/9eco/9hub/main/install.sh | sh
```

```bat
:: Windows (Command Prompt or PowerShell)
powershell -ExecutionPolicy Bypass -c "irm https://raw.githubusercontent.com/9eco/9hub/main/install.ps1 | iex"
```

The options (version, folder, no `PATH` change, no start) are listed at the top of
[install.sh](../install.sh) and [install.ps1](../install.ps1). To uninstall, run `9hub stop` and delete
`~/.local/bin/9hub`, or `%LOCALAPPDATA%\Programs\9hub` on Windows. With npm on Windows, run `9hub stop`
before you update: Windows does not replace a running program.

**From source** (Rust 1.85 or newer; router and CLI only, the
[web app needs one more step](remote-dashboard.md#where-the-web-ui-comes-from)):

```bash
cargo install --locked --git https://github.com/9eco/9hub ninehub
```

The package is called `ninehub`; the binary it installs is `9hub`. On Linux, install the
D-Bus headers first (used for the OS keychain): `sudo apt-get install pkg-config libdbus-1-dev`
on Debian/Ubuntu, `sudo dnf install pkgconf dbus-devel` on Fedora.

**Prebuilt binary:** download the archive for your platform from
[Releases](https://github.com/9eco/9hub/releases), check it against `SHA256SUMS.txt`,
and put `9hub` (or `9hub.exe`) on your `PATH`:

```bash
sha256sum -c SHA256SUMS.txt --ignore-missing
tar -xzf 9hub-v0.4.1-x86_64-unknown-linux-gnu.tar.gz
sudo mv 9hub-v0.4.1-x86_64-unknown-linux-gnu/9hub /usr/local/bin/
```

On macOS, binaries are not notarized yet. If Gatekeeper blocks the binary, run
`xattr -d com.apple.quarantine ./9hub`.

**Desktop app:** grab the installer for your OS from the same release. It includes the router, so
you don't need the CLI to use it. See [desktop.md](desktop.md).

### Homebrew

On macOS (Apple Silicon or Intel) and Linux (x86_64 or aarch64) with [Homebrew](https://brew.sh):

```bash
brew install 9eco/tap/9hub
9hub --version
```

This installs the same prebuilt `9hub` binary as the release page (dashboard included), checked
against the release's SHA-256 sums. It is not quarantined, so the Gatekeeper step above is not
needed. If brew reports that the tap does not exist, it has not been published yet: use the
prebuilt binaries above meanwhile.

- The formula is called `ninehub`, because Homebrew class names cannot start with a digit;
  `9hub` is an alias. The command is `9hub`.
- Homebrew 6 requires trust for third-party taps. Installing by the full name trusts this one
  formula. To use short names (`brew upgrade ninehub`, `brew services ...`), run
  `brew trust --formula 9eco/tap/ninehub` once.
- Run it in the background and at login with `brew services start ninehub` (logs in
  `$(brew --prefix)/var/log/9hub.log`), or just type `9hub`.
- Update with `brew update && brew upgrade ninehub`.

**Why there is no cask for the desktop app:** the `.dmg` is not signed with an Apple Developer ID
or notarized. Homebrew disables casks in its official repository that fail macOS Gatekeeper checks
(from September 2026) and has deprecated `--no-quarantine`, the flag that used to bypass them. A
cask in our own tap would still download a quarantined app that macOS blocks, so it would add
nothing over the `.dmg` on the release page. A cask will follow once the app is signed and
notarized.

## 2. Open the web app

```bash
9hub            # same as `9hub open`
```

This starts the hub in the background and opens the web app in your browser, signed in through a link
that works once. Type `9hub` again whenever you want the web app back. Over SSH or without a desktop it
prints the link instead.

- `9hub stop` stops the hub. It also stops when your computer restarts, so run `9hub` after that.
- `9hub serve` runs the router in the terminal instead, with its log on screen. Services, containers
  and scripts should use it. (Plain `9hub` does the same when it is not run in a terminal.)
- The background log is `hub.log` in the data folder.

On first run 9Hub creates `config.toml` (see [configuration.md](configuration.md)) with a random
local client key (`sk-hub-…`) and the built-in profiles, then listens on `http://127.0.0.1:31391`.

Check it from another terminal:

```bash
curl http://127.0.0.1:31391/health
9hub status
```

## 3. Add a provider key

Keys are read from **stdin** so they never end up in your shell history or process list (run
without a pipe and you'll be prompted instead):

```bash
echo "$ANTHROPIC_API_KEY"  | 9hub add-key anthropic
echo "$OPENROUTER_API_KEY" | 9hub add-key openrouter --label personal
echo "$DEEPSEEK_API_KEY"   | 9hub add-key deepseek
```

- `--label` names the account (handy when you add several keys for one provider).
- `--base-url` overrides the provider's URL for this account (for example a remote Ollama).
- Keys are stored in your OS keychain. Set `NINEHUB_SECRETS=file` to use a `0600` file instead.

Built-in provider ids: `anthropic`, `openai`, `gemini`, `openrouter`, `deepseek`, `ollama`, `zai`,
`minimax`, `moonshot`, `dashscope`, `xai`, `mistral`, `groq`, `cerebras`, `cohere`, `together`,
`fireworks`, `nvidia`, `nebius`, `siliconflow`, `hyperbolic`, `chutes`. List them with
`9hub providers`; the full table is in the [README](../README.md#supported-providers).

**Ollama** needs no API key, but the router only uses providers that have an enabled account, so
register it too: `9hub add-key ollama` (no key is asked for). Add `--base-url` if Ollama isn't
on `http://127.0.0.1:11434`.

You can add as many providers as you like. The default `hub/balanced` profile uses whatever you have
configured and skips the rest (the route reason says `no enabled <provider> account`).

## 4. Connect your coding tool

```bash
9hub clients                 # what's installed, what's connected, auto or manual
9hub connect claude-code     # or: opencode
```

For Claude Code, restart any running `claude` sessions and run `/status`: it should show the
9Hub base URL. For Codex, restart `codex` after `9hub connect codex`. For Cline and Cursor,
`9hub connect <client>` prints the exact settings
to paste. See [clients.md](clients.md).

Undo at any time:

```bash
9hub disconnect claude-code
```

## 5. Watch it work

- Desktop app: the **Live** page streams each request with its route reason, tokens, cost and
  Squeeze savings.
- CLI: `9hub status`.

## Upgrading from 9AIHub

9AIHub was renamed to 9Hub in v0.4.0, and the command is now `9hub`. Install the new version, stop
the old one, and start `9hub` or the 9Hub app.

- **Settings, keys, usage history and chats carry over.** 9Hub keeps using an existing `9aihub`
  config and data folder where it is. Only new installs create a `9hub` folder.
- **Connected tools keep working**, because the address and proxy key do not change. Codex, OpenCode
  and Factory Droid show as not connected until you run `9hub connect <tool>` once, which replaces
  the old entry. `9hub disconnect <tool>` still restores the original settings.
- **Environment variables** named `NINEAIHUB_*` still work. The new names start with `NINEHUB_`,
  and win if both are set.
- **Request headers** `x-9aihub-*` are still accepted. Response headers are now `x-9hub-*` only, so
  update scripts that read `x-9aihub-route` or `x-9aihub-attempts`.
- **Web dashboard**: everyone signs in once more.
- **Desktop app**: it installs next to the old one. Quit and remove 9AIHub after 9Hub has started.
- **Remove the old command** yourself, e.g. `sudo rm /usr/local/bin/9aihub`, or
  `cargo uninstall nineaihub`.
- **Docker and systemd**: see [server mode](server-mode.md#upgrading-from-9aihub).

## Troubleshooting

Run `9hub doctor` first. It checks your config file, the port, the database, the secrets backend
and client connections. `9hub doctor --network` also sends a tiny test request through each enabled
account (the router must be running).

| Symptom | Likely cause |
|---|---|
| `401` from 9Hub | The client isn't sending your `sk-hub-…` proxy key (`9hub key --show` prints it). Tools must use the proxy key, not the `sk-hub-admin-…` admin token. |
| `403` from `/api/*` | The admin API only answers this computer directly: no tunnels or reverse proxies. |
| `no enabled account` | You asked for a provider/model you have no key for. Add one, or use a `hub/*` profile. |
| Claude Code warns about two credentials | `ANTHROPIC_API_KEY` is also set in `~/.claude/settings.json` or your shell; remove it. |
| Port 31391 in use | Another 9Hub (maybe the desktop app) is already running, or change `port` in `config.toml`. |
| Keychain errors on a headless Linux box | Use `NINEHUB_SECRETS=file`. |

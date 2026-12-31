#!/usr/bin/env bash
# End-to-end check of the ways to install 9Hub, against a fake release made from a local build.
# Runs on Linux, macOS and Windows (Git Bash); used by .github/workflows/install.yml.
#
#   cargo build -p ninehub && scripts/test-install.sh target/debug/9hub
#
# Covers: install.sh / install.ps1 (fresh install, bad checksum, update while running) and the npm
# packages (install from tarballs, run through the launcher). Uses temporary folders only; on
# Windows it does not touch the user PATH.
set -euo pipefail
bin="$(cd "$(dirname "${1:?usage: test-install.sh <9hub binary>}")" && pwd)/$(basename "$1")"
repo="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
port=31977
server_pid=""
cleanup() {
  [ -z "$server_pid" ] || kill "$server_pid" 2>/dev/null || true
  "$bin" stop >/dev/null 2>&1 || true
  rm -rf "$work" 2>/dev/null || true
}
trap cleanup EXIT

win=""; case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) win=1 ;; esac
native() { if [ -n "$win" ]; then cygpath -m "$1"; else echo "$1"; fi; }
ok() { echo "ok: $*"; }
fail() { echo "FAILED: $*" >&2; exit 1; }

# Debug symbols make a debug build hundreds of MB; the archives do not need them.
if [ -z "$win" ]; then cp "$bin" "$work/9hub" && strip "$work/9hub" && bin="$work/9hub"; fi
version="$("$bin" --version | awk '{print $2}' | tr -d '\r')"
export NINEHUB_HOME="$(native "$work")/home" NINEHUB_UI_DIR="$(native "$work")/ui"
export NINEHUB_PORT=$port NINEHUB_SECRETS=file NINEHUB_CATALOG_AUTO_UPDATE=0
mkdir -p "$work/ui" "$work/release"
echo '<html></html>' > "$work/ui/index.html"

# --- fake release: every target gets the local binary ------------------------------------------
py="$(command -v python3 || command -v python)"
for t in aarch64-apple-darwin x86_64-apple-darwin aarch64-unknown-linux-gnu x86_64-unknown-linux-gnu x86_64-pc-windows-msvc; do
  name="9hub-v$version-$t"
  mkdir "$work/release/$name"
  case "$t" in
    *windows*)
      cp "$bin" "$work/release/$name/9hub.exe"
      (cd "$work/release" && "$py" -m zipfile -c "$name.zip" "$name") ;;
    *)
      cp "$bin" "$work/release/$name/9hub"
      tar -C "$work/release" -czf "$work/release/$name.tar.gz" "$name" ;;
  esac
  rm -rf "$work/release/$name"
done
(cd "$work/release" && if command -v sha256sum >/dev/null; then sha256sum 9hub-*; else shasum -a 256 9hub-*; fi > SHA256SUMS.txt)
mkdir "$work/bad" && cp "$work/release"/9hub-* "$work/bad/"
sed 's/^[0-9a-f]\{8\}/00000000/' "$work/release/SHA256SUMS.txt" > "$work/bad/SHA256SUMS.txt"
"$py" -m http.server 31978 --bind 127.0.0.1 --directory "$(native "$work")" >/dev/null 2>&1 &
server_pid=$!
for _ in $(seq 50); do curl -fs http://127.0.0.1:31978/release/SHA256SUMS.txt >/dev/null && break; sleep 0.1; done

# --- installer script ----------------------------------------------------------------------------
dir="$work/bin dir"
install() { # release-folder
  export NINEHUB_DOWNLOAD_BASE="http://127.0.0.1:31978/$1" NINEHUB_NO_OPEN=1
  if [ -n "$win" ]; then
    # Windows PowerShell 5.1, the one every Windows has.
    NINEHUB_INSTALL_DIR="$(cygpath -w "$dir")" NINEHUB_NO_MODIFY_PATH=1 \
      powershell -NoProfile -ExecutionPolicy Bypass -c "Get-Content -Raw '$(cygpath -w "$repo/install.ps1")' | iex"
  else
    HOME="$work/user" SHELL=/bin/bash NINEHUB_INSTALL_DIR="$dir" sh < "$repo/install.sh"
  fi
}
mkdir -p "$work/user"
if install bad >"$work/bad.log" 2>&1; then fail "a wrong checksum was accepted"; fi
grep -q "does not match" "$work/bad.log" || { cat "$work/bad.log"; fail "expected a checksum error"; }
[ ! -e "$dir/9hub" ] && [ ! -e "$dir/9hub.exe" ] || fail "a bad download was installed"
ok "bad checksum refused"

install release
"$dir/9hub" --version | grep "$version" >/dev/null || fail "installed binary"
ok "fresh install"
if [ -z "$win" ]; then
  install release
  [ "$(cat "$work/user/.bashrc" "$work/user/.bash_profile" 2>/dev/null | grep -c '^export PATH=')" = 1 ] || fail "PATH line must be added exactly once"
  ok "PATH line added once"
fi

"$dir/9hub" open --no-browser | grep "127.0.0.1:$port/#/?signin=" >/dev/null || fail "no sign-in link"
install release
"$dir/9hub" --version >/dev/null
curl -fs "http://127.0.0.1:$port/health" >/dev/null || fail "updating stopped the running hub"
"$dir/9hub" stop
ok "update while running"

# --- npm packages --------------------------------------------------------------------------------
node "$repo/packaging/npm/build.mjs" "v$version" --dist "$(native "$work/release")" --out "$(native "$work/npm")"
"$repo/packaging/npm/publish.sh" "$work/npm" --dry-run >"$work/publish.log" 2>&1 || { cat "$work/publish.log"; fail "npm publish --dry-run"; }
# Quoted relative path: npm on Windows gets no MSYS path this way.
cd "$work/npm"
plat="$(node -p '`9hub-${process.platform}-${process.arch}`')"
npm pack ./9hub "./$plat" >/dev/null 2>&1
npm install -g --prefix "$(native "$work/prefix")" "./9hub-$version.tgz" "./$plat-$version.tgz" --omit=optional --no-audit --no-fund >/dev/null
npmbin="$work/prefix/bin/9hub"; [ -z "$win" ] || npmbin="$work/prefix/9hub"
"$npmbin" --version | grep "$version" >/dev/null || fail "npm launcher"
"$npmbin" open --no-browser | grep signin= >/dev/null || fail "npm launcher: open"
"$npmbin" stop
if "$npmbin" no-such-command 2>/dev/null; then fail "the launcher hides exit codes"; fi
ok "npm packages"

#!/bin/sh
# 9Hub installer for macOS and Linux.
#
#   curl -fsSL https://raw.githubusercontent.com/9eco/9hub/main/install.sh | sh
#
# Downloads the release binary for this computer, checks its SHA-256 sum, installs it to
# ~/.local/bin (no sudo) and opens the web app. Run it again to update.
#
# Options (environment variables):
#   NINEHUB_VERSION=v0.4.0       install this release instead of the latest
#   NINEHUB_INSTALL_DIR=DIR      install here instead of ~/.local/bin
#   NINEHUB_NO_MODIFY_PATH=1     do not add the folder to PATH in your shell profile
#   NINEHUB_NO_OPEN=1            do not start 9Hub after installing
#   NINEHUB_DOWNLOAD_BASE=URL    folder with the archives and SHA256SUMS.txt (mirrors, tests)
set -eu

say() { printf '%s\n' "$*"; }
die() { printf 'error: %s\n' "$*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1; }

fetch() { # url file
  if have curl; then curl -fsSL --retry 3 -o "$2" "$1"
  elif have wget; then wget -q -O "$2" "$1"
  else die "curl or wget is needed"; fi
}

sha256() {
  if have sha256sum; then sha256sum "$1" | cut -d' ' -f1
  elif have shasum; then shasum -a 256 "$1" | cut -d' ' -f1
  else die "sha256sum or shasum is needed to check the download"; fi
}

add_to_path() { # dir
  # Written literally into the profile, so the home folder stays a variable.
  case "$1" in "$HOME"/*) shown="\$HOME${1#"$HOME"}" ;; *) shown="$1" ;; esac
  line="export PATH=\"$shown:\$PATH\""
  case "$(basename "${SHELL:-sh}")" in
    zsh) rc="${ZDOTDIR:-$HOME}/.zshrc" ;;
    bash) if [ "$(uname -s)" = Darwin ]; then rc="$HOME/.bash_profile"; else rc="$HOME/.bashrc"; fi ;;
    fish) rc="${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/9hub.fish"; line="fish_add_path \"$shown\"" ;;
    *) rc="$HOME/.profile" ;;
  esac
  if [ -f "$rc" ] && grep -qF "$line" "$rc"; then :; else
    mkdir -p "$(dirname "$rc")"
    printf '\n# 9Hub\n%s\n' "$line" >> "$rc" || die "cannot write $rc; add $1 to PATH yourself"
    say "Added $1 to PATH in $rc"
  fi
  say "Open a new terminal before you type 9hub."
}

main() {
  case "$(uname -s)" in
    Darwin) os=apple-darwin ;;
    Linux) os=unknown-linux-gnu ;;
    *) die "this installer is for macOS and Linux; on Windows see https://github.com/9eco/9hub#1-install" ;;
  esac
  case "$(uname -m)" in
    x86_64|amd64) arch=x86_64 ;;
    arm64|aarch64) arch=aarch64 ;;
    *) die "no prebuilt binary for $(uname -m); build from source: https://github.com/9eco/9hub" ;;
  esac
  # A shell running under Rosetta reports x86_64 on Apple Silicon.
  if [ "$os" = apple-darwin ] && [ "$(sysctl -n hw.optional.arm64 2>/dev/null || true)" = 1 ]; then arch=aarch64; fi
  if [ "$os" = unknown-linux-gnu ] && ldd --version 2>&1 | grep -qi musl; then
    die "Alpine and other musl systems are not supported; use Docker: https://github.com/9eco/9hub/blob/main/docs/server-mode.md"
  fi
  target="$arch-$os"

  releases=https://github.com/9eco/9hub/releases
  if [ -n "${NINEHUB_DOWNLOAD_BASE:-}" ]; then base="$NINEHUB_DOWNLOAD_BASE"
  elif [ -n "${NINEHUB_VERSION:-}" ]; then base="$releases/download/v${NINEHUB_VERSION#v}"
  else base="$releases/latest/download"; fi

  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  trap 'exit 1' HUP INT TERM

  fetch "$base/SHA256SUMS.txt" "$tmp/sums" || die "cannot download $base/SHA256SUMS.txt"
  # The sums file names the archive with its version, so "latest" needs no API call.
  entry="$(tr -d '\r' < "$tmp/sums" | awk -v t="-$target.tar.gz" '{ n = $2; sub(/^\*/, "", n) } n ~ /^9hub-v[0-9A-Za-z._+-]+$/ && substr(n, length(n) - length(t) + 1) == t { print $1, n; exit }')"
  [ -n "$entry" ] || die "this release has no 9hub build for $target"
  want="${entry%% *}"; archive="${entry#* }"

  say "Downloading $archive"
  fetch "$base/$archive" "$tmp/$archive" || die "cannot download $base/$archive"
  [ "$(sha256 "$tmp/$archive")" = "$want" ] || die "$archive does not match its SHA-256 sum; nothing was installed"
  tar -xzf "$tmp/$archive" -C "$tmp"
  new="$tmp/${archive%.tar.gz}/9hub"
  if ! "$new" --version >/dev/null 2>"$tmp/err"; then
    cat "$tmp/err" >&2
    if grep -q libdbus "$tmp/err"; then
      die "install the D-Bus library first (Debian/Ubuntu: sudo apt-get install libdbus-1-3; Fedora: sudo dnf install dbus-libs)"
    fi
    die "the downloaded binary does not run on this system"
  fi

  dir="${NINEHUB_INSTALL_DIR:-$HOME/.local/bin}"
  mkdir -p "$dir" || die "cannot create $dir"
  dir="$(cd "$dir" && pwd)"
  # Copy next to the target, then rename: replaces a running 9hub safely.
  cp "$new" "$dir/.9hub.new" && chmod 755 "$dir/.9hub.new" && mv -f "$dir/.9hub.new" "$dir/9hub" \
    || die "cannot write to $dir"
  say "Installed $("$dir/9hub" --version) to $dir/9hub"

  case ":$PATH:" in
    *":$dir:"*)
      first="$(command -v 9hub || true)"
      if [ -n "$first" ] && [ "$first" != "$dir/9hub" ]; then
        say "Note: typing 9hub runs $first, which comes earlier in PATH."
      fi ;;
    *) if [ -z "${NINEHUB_NO_MODIFY_PATH:-}" ]; then add_to_path "$dir"; else say "Add $dir to your PATH."; fi ;;
  esac

  if [ -z "${NINEHUB_NO_OPEN:-}" ] && [ -z "${CI:-}" ] && [ -t 1 ]; then
    say ""
    "$dir/9hub" open
  else
    say "Start it with: 9hub"
  fi
}

main

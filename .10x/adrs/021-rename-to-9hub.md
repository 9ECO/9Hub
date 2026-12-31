# ADR-021: Rename 9AIHub to 9Hub

- Status: accepted
- Date: 2026-12-31

## Context

The owner renamed the product to 9Hub and moves the repository from `modoro-digital/9AiHub` to
`9eco/9hub`. v0.2.0 and v0.3.0 are public, so some people have settings, encrypted keys and connected
tools that carry the old name.

## Decision

- Everything a person sees or types uses the new name: `9hub`, `NINEHUB_*`, `x-9hub-*`,
  `ghcr.io/9eco/9hub`, crate and formula `ninehub` (neither can start with a digit).
- Files are never moved. `hub_store::Paths` uses an existing `9aihub` folder or `9aihub.db` when no
  `9hub` one exists (`crates/hub-store/src/legacy.rs`).
- `NINEAIHUB_*` variables are copied to their new names at start-up. `x-9aihub-*` request headers are
  renamed on arrival, because ignoring `x-9aihub-shield: off` would change what leaves the machine.
- `hub-connect` finds the old `.9aihub.json` / `.9aihub.bak` files, so connect migrates and
  disconnect still restores the original.
- These identifiers keep the old name for good, because changing them loses data: the OS keychain
  service, the encrypted secrets format and its AAD, the Secret Shield key derivation, the reasoning
  blob prefix, the browser storage keys of the UI, and the Tauri bundle id `dev.9aihub.desktop`.
- Changelog entries, ADRs and decision records from before the rename are left as written.

## Consequences

- Response headers change without an alias, and session cookies are renamed, so people sign in once.
- The compose project and volume names change. Existing servers keep their old compose file.
- Nobody may create a new `modoro-digital/9AiHub` repository: that would break GitHub's redirects,
  which v0.3.0 and earlier rely on.

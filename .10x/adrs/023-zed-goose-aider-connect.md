# ADR-023: Connect Zed, Goose and Aider automatically

**Status:** Accepted
**Date:** 2027-01-01 · **Feature:** client connect
**Builds on:** the hub-connect safety model (`crates/hub-connect`, docs/clients.md), ADR-019

## Context
These three were manual clients: 9Hub printed steps. Their files were left alone because Zed's allows
comments and the other two are YAML, and hub-connect could only edit strict JSON, TOML and dotenv.

Checked by running the real tools (Zed 1.33.0, goose 1.60.2, aider 0.86.2) against a hub:

- **Zed** loads `language_models.openai_compatible.<name>` and `agent.default_model` from
  `settings.json`. Keys come from the system keychain or an environment variable, never the file.
- **Goose** loads every `*.json` in `custom_providers/`. A static `Authorization` header with
  `requires_auth: false` works without the keyring.
- **Aider** lets `openai-api-key` in its config win over an exported `OPENAI_API_KEY`. It refuses to
  start when `~/.aider.conf.yml` is empty. It offers a help page at each start for unknown models.

## Decision
- **JSONC** (Zed): `jsonc-parser` syntax tree for inserts and removals, byte ranges for replacements.
  Only what Zed accepts parses (comments, trailing commas).
- **YAML** (Goose, Aider): only top-level keys are edited, by whole lines. `yaml-rust2` locates them,
  and every result is parsed again before it is accepted. Layouts where a key does not own its lines
  (flow style, indented root, several documents) are refused, as is an edit that breaks an anchor.
  No format-preserving YAML library was needed for two or three scalar keys.
- **Goose's provider file is entirely ours.** What was there before (or nothing) is recorded in the
  sidecar of `config.yaml`, not next to the file, because goose would load a `*.json` sidecar as a
  provider. It is written before `config.yaml` refers to it.
- **A config file we created is deleted** on disconnect when it is empty again (Zed, Goose, Aider).
- **The Zed key is not automated.** Writing another app's keychain entry would trigger OS prompts and
  depend on Zed internals. `connect` says what to do and where.
- Context window declared to Zed and Goose: 128,000, as in the earlier manual steps.

## Consequences
- Three more one-command clients; Zed has one manual step, once.
- Zed shows as connected before the key is pasted, because 9Hub cannot see the keychain.
- Re-connecting resets Zed's default model to 9Hub if another was picked in its panel.
- Two small dependencies (both MIT or Apache-2.0).

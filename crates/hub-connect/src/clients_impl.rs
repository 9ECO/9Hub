//! Per-client knowledge: where each tool keeps its config, what 9Hub writes
//! there, and the manual instructions shown in the UI.

use crate::doc::{self, kp, ConfigDoc, DotenvDoc, JsonDoc, Setting, State, TomlDoc};
use crate::fsutil;
use crate::jsonc::JsoncDoc;
use crate::ojson::select;
use crate::yaml::YamlDoc;
use crate::{
    ClientDetails, ClientInfo, ConnectError, ConnectOptions, ConnectReport, Env, HubEndpoint,
    ModelSlot, Result,
};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Our provider id inside client configs (Codex, OpenCode).
pub const PROVIDER_ID: &str = "9hub";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    Json,
    Toml,
    /// Flat `KEY=value` file (DeepSeek Harness `~/.dsh/.env`).
    Dotenv,
    /// JSON with comments and trailing commas, edited in place (Zed).
    Jsonc,
    /// Top-level keys of a YAML mapping, edited in place (Goose, Aider).
    Yaml,
}

impl Format {
    /// Disconnect deletes a file 9Hub created once it is empty again. Aider
    /// refuses to start with an empty config, so leaving one is not harmless.
    fn removes_created_file(self) -> bool {
        matches!(self, Format::Jsonc | Format::Yaml)
    }
}

/// Normalized hub root without trailing `/` or `/v1`.
pub fn hub_root(base_url: &str) -> String {
    let t = base_url.trim().trim_end_matches('/');
    t.strip_suffix("/v1").unwrap_or(t).to_string()
}

fn openai_base(hub: &HubEndpoint) -> String {
    format!("{}/v1", hub_root(&hub.base_url))
}

/// Does `url` point at this hub (root or `/v1`)?
fn points_to_hub(url: &str, hub: &HubEndpoint) -> bool {
    hub_root(url).eq_ignore_ascii_case(&hub_root(&hub.base_url))
}

fn parse_doc(format: Format, text: &str, file: &Path) -> Result<Box<dyn ConfigDoc>> {
    let name = file.display().to_string();
    Ok(match format {
        Format::Json => Box::new(JsonDoc::parse(text, &name)?),
        Format::Toml => Box::new(TomlDoc::parse(text, &name)?),
        Format::Dotenv => Box::new(DotenvDoc::parse(text)),
        Format::Jsonc => Box::new(JsoncDoc::parse(text, &name)?),
        Format::Yaml => Box::new(YamlDoc::parse(text, &name)?),
    })
}

fn load_doc(format: Format, file: &Path) -> Option<Box<dyn ConfigDoc>> {
    let text = fsutil::read_opt(file).ok()??;
    parse_doc(format, &text, file).ok()
}

// --------------------------------------------------------------- paths ----

fn claude_settings(env: &Env) -> PathBuf {
    env.home.join(".claude").join("settings.json")
}

fn codex_config(env: &Env) -> PathBuf {
    env.home.join(".codex").join("config.toml")
}

fn opencode_dir(env: &Env) -> PathBuf {
    env.home.join(".config").join("opencode")
}

/// `opencode.json`, or `opencode.jsonc` when only that exists.
fn opencode_config(env: &Env) -> PathBuf {
    let dir = opencode_dir(env);
    let json = dir.join("opencode.json");
    let jsonc = dir.join("opencode.jsonc");
    if !json.exists() && jsonc.exists() {
        jsonc
    } else {
        json
    }
}

fn qwen_settings(env: &Env) -> PathBuf {
    env.home.join(".qwen").join("settings.json")
}

fn droid_settings(env: &Env) -> PathBuf {
    env.home.join(".factory").join("settings.json")
}

/// DeepSeek Harness home. dsh uses `$DSH_HOME`, default `~/.dsh`
/// (`%USERPROFILE%\.dsh` on Windows); we use the default.
fn dsh_home(env: &Env) -> PathBuf {
    env.home.join(".dsh")
}

/// `$DSH_HOME/.env`: the dsh launcher (CLI and desktop) loads it as the
/// lowest environment layer, and it may set `DEEPSEEK_BASE_URL`.
fn dsh_env_file(env: &Env) -> PathBuf {
    dsh_home(env).join(".env")
}

/// Per-user config root: `%APPDATA%` on Windows, `~/.config` elsewhere.
fn config_root(env: &Env) -> PathBuf {
    if cfg!(windows) {
        env.system_dir("APPDATA")
            .unwrap_or_else(|| env.home.join("AppData").join("Roaming"))
    } else {
        env.home.join(".config")
    }
}

/// `$XDG_CONFIG_HOME` when set, else [`config_root`].
fn xdg_config_root(env: &Env) -> PathBuf {
    if cfg!(windows) {
        return config_root(env);
    }
    env.system_dir("XDG_CONFIG_HOME")
        .unwrap_or_else(|| config_root(env))
}

/// Zed follows `$XDG_CONFIG_HOME` on Linux but always uses `~/.config/zed` on
/// macOS. Source: https://zed.dev/docs/configuring-zed
fn zed_dir(env: &Env) -> PathBuf {
    if cfg!(windows) {
        config_root(env).join("Zed")
    } else if cfg!(target_os = "macos") {
        config_root(env).join("zed")
    } else {
        xdg_config_root(env).join("zed")
    }
}

fn zed_settings(env: &Env) -> PathBuf {
    zed_dir(env).join("settings.json")
}

/// `~/.config/goose`, `%APPDATA%\Block\goose\config` on Windows.
/// Source: https://block.github.io/goose/docs/guides/config-files
fn goose_dir(env: &Env) -> PathBuf {
    if let Some(root) = env.system_dir("GOOSE_PATH_ROOT") {
        return root.join("config");
    }
    let base = xdg_config_root(env);
    if cfg!(windows) {
        base.join("Block").join("goose").join("config")
    } else {
        base.join("goose")
    }
}

fn goose_config(env: &Env) -> PathBuf {
    goose_dir(env).join("config.yaml")
}

fn goose_provider_file(env: &Env) -> PathBuf {
    goose_dir(env)
        .join("custom_providers")
        .join(format!("{GOOSE_PROVIDER}.json"))
}

fn aider_config(env: &Env) -> PathBuf {
    env.home.join(".aider.conf.yml")
}

fn dir_has_prefix(dir: &Path, prefix: &str) -> bool {
    std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .any(|e| e.file_name().to_string_lossy().starts_with(prefix))
        })
        .unwrap_or(false)
}

// ------------------------------------------------------------ registry ----

/// Static facts about a supported tool.
pub(crate) struct ClientDef {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// Official setup docs for the values 9Hub writes or shows.
    pub docs: &'static str,
    /// Wire protocol the tool uses against 9Hub.
    pub protocol: Protocol,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Protocol {
    Anthropic,
    OpenAi,
}

impl Protocol {
    fn as_str(self) -> &'static str {
        match self {
            Protocol::Anthropic => "anthropic",
            Protocol::OpenAi => "openai",
        }
    }
}

/// Registry in display order (`crate::SUPPORTED` mirrors the ids).
pub(crate) const DEFS: &[ClientDef] = &[
    ClientDef {
        id: "claude-code",
        name: "Claude Code",
        description: "Anthropic's terminal coding agent. Map its Opus, Sonnet and Haiku tiers to any 9Hub model.",
        docs: "https://code.claude.com/docs/en/llm-gateway-connect",
        protocol: Protocol::Anthropic,
    },
    ClientDef {
        id: "codex",
        name: "Codex CLI",
        description: "OpenAI's coding agent for the terminal, via 9Hub's Responses API (/v1/responses).",
        docs: "https://developers.openai.com/codex/config-advanced",
        protocol: Protocol::OpenAi,
    },
    ClientDef {
        id: "opencode",
        name: "OpenCode",
        description: "Open-source terminal agent. 9Hub becomes a provider with a main and a small model.",
        docs: "https://opencode.ai/v1/docs/providers",
        protocol: Protocol::OpenAi,
    },
    ClientDef {
        id: "qwen-code",
        name: "Qwen Code",
        description: "Qwen's open-source CLI agent, set up as an OpenAI-compatible model provider.",
        docs: "https://qwenlm.github.io/qwen-code-docs/en/users/configuration/model-providers/",
        protocol: Protocol::OpenAi,
    },
    ClientDef {
        id: "droid",
        name: "Factory Droid",
        description: "Factory's agent CLI. Adds up to three 9Hub custom models (BYOK) to its model picker.",
        docs: "https://docs.factory.ai/model-independence/byok",
        protocol: Protocol::Anthropic,
    },
    ClientDef {
        id: "deepseek-harness",
        name: "DeepSeek Harness",
        description: "DeepSeek's open-source agent harness (dsh). Its DeepSeek route talks Anthropic Messages to 9Hub.",
        docs: "https://github.com/deepseek-ai/deepseek-harness/blob/main/packages/llm/llm-deepseek/README.md",
        protocol: Protocol::Anthropic,
    },
    ClientDef {
        id: "cline",
        name: "Cline",
        description: "Autonomous coding agent for VS Code, via its OpenAI Compatible provider.",
        docs: "https://docs.cline.bot/provider-config/openai-compatible",
        protocol: Protocol::OpenAi,
    },
    ClientDef {
        id: "kilo-code",
        name: "Kilo Code",
        description: "Open-source agent for VS Code and JetBrains, via a custom OpenAI Compatible provider.",
        docs: "https://kilo.ai/docs/providers/openai-compatible",
        protocol: Protocol::OpenAi,
    },
    ClientDef {
        id: "roo-code",
        name: "Roo Code",
        description: "Multi-mode coding agent for VS Code, via its OpenAI Compatible provider.",
        docs: "https://docs.roocode.com/providers/openai-compatible",
        protocol: Protocol::OpenAi,
    },
    ClientDef {
        id: "continue",
        name: "Continue",
        description: "Open-source IDE assistant. Add 9Hub as a model in config.yaml.",
        docs: "https://docs.continue.dev/customize/model-providers/top-level/openai",
        protocol: Protocol::OpenAi,
    },
    ClientDef {
        id: "zed",
        name: "Zed",
        description: "Fast collaborative editor. 9Hub becomes a model provider for its agent; paste the hub key once.",
        docs: "https://zed.dev/docs/ai/use-api-access",
        protocol: Protocol::OpenAi,
    },
    ClientDef {
        id: "crush",
        name: "Crush",
        description: "Charm's glamorous terminal coding agent, via a custom completions provider.",
        docs: "https://github.com/charmbracelet/crush#custom-providers",
        protocol: Protocol::OpenAi,
    },
    ClientDef {
        id: "goose",
        name: "Goose",
        description: "Open-source on-machine agent (CLI and desktop). 9Hub becomes a custom provider.",
        docs: "https://block.github.io/goose/docs/getting-started/providers",
        protocol: Protocol::OpenAi,
    },
    ClientDef {
        id: "aider",
        name: "Aider",
        description: "AI pair programming in your terminal, with a main and a weak model.",
        docs: "https://aider.chat/docs/llms/openai-compat.html",
        protocol: Protocol::OpenAi,
    },
    ClientDef {
        id: "cursor",
        name: "Cursor",
        description: "AI code editor. Its custom endpoints are called from Cursor's cloud, so a local hub can't be used.",
        docs: "https://forum.cursor.com/t/how-to-use-a-custom-openai-compatible-api-in-cursor-setup-limits-and-tips/171497",
        protocol: Protocol::OpenAi,
    },
];

/// Short names accepted wherever a client id is (`dsh` → `deepseek-harness`).
pub(crate) fn canonical(id: &str) -> &str {
    match id {
        "dsh" => "deepseek-harness",
        other => other,
    }
}

pub(crate) fn def(id: &str) -> Option<&'static ClientDef> {
    DEFS.iter().find(|d| d.id == id)
}

fn display_name(id: &str) -> Option<&'static str> {
    def(id).map(|d| d.name)
}

// --------------------------------------------------------- model slots ----

/// A model setting the user can map to any 9Hub target.
pub(crate) struct SlotDef {
    pub key: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// Where it lives, for display (`env.ANTHROPIC_DEFAULT_OPUS_MODEL`).
    pub setting: &'static str,
    /// Key path holding the model id.
    pub read: &'static [&'static str],
    /// Prefix the client stores before our model id (`9hub/` in OpenCode).
    pub strip: &'static str,
    /// Falls back to the hub's default model when unset.
    pub uses_default: bool,
}

/// Claude Code model env vars. All of these are documented on
/// https://code.claude.com/docs/en/model-config ("Environment variables" /
/// model aliases): `ANTHROPIC_DEFAULT_{OPUS,SONNET,HAIKU}_MODEL` set what the
/// `opus`/`sonnet`/`haiku` aliases resolve to, `CLAUDE_CODE_SUBAGENT_MODEL`
/// the subagent model and `ANTHROPIC_MODEL` the model sessions start on.
/// They can be set in the `env` block of `~/.claude/settings.json`.
const CLAUDE_SLOTS: &[SlotDef] = &[
    SlotDef {
        key: "opus",
        label: "Opus",
        description: "Most capable tier: the `opus` alias and plan mode.",
        setting: "env.ANTHROPIC_DEFAULT_OPUS_MODEL",
        read: &["env", "ANTHROPIC_DEFAULT_OPUS_MODEL"],
        strip: "",
        uses_default: false,
    },
    SlotDef {
        key: "sonnet",
        label: "Sonnet",
        description: "Everyday tier: the `sonnet` alias and the usual default.",
        setting: "env.ANTHROPIC_DEFAULT_SONNET_MODEL",
        read: &["env", "ANTHROPIC_DEFAULT_SONNET_MODEL"],
        strip: "",
        uses_default: false,
    },
    SlotDef {
        key: "haiku",
        label: "Haiku",
        description: "Fast tier: the `haiku` alias and background tasks.",
        setting: "env.ANTHROPIC_DEFAULT_HAIKU_MODEL",
        read: &["env", "ANTHROPIC_DEFAULT_HAIKU_MODEL"],
        strip: "",
        uses_default: false,
    },
    SlotDef {
        key: "subagent",
        label: "Subagents",
        description: "Model used by subagents (Task tool).",
        setting: "env.CLAUDE_CODE_SUBAGENT_MODEL",
        read: &["env", "CLAUDE_CODE_SUBAGENT_MODEL"],
        strip: "",
        uses_default: false,
    },
    SlotDef {
        key: "model",
        label: "Startup model",
        description: "Model new sessions start on (otherwise Claude Code picks one).",
        setting: "env.ANTHROPIC_MODEL",
        read: &["env", "ANTHROPIC_MODEL"],
        strip: "",
        uses_default: false,
    },
];

/// OpenCode `model` and `small_model` ("a separate model for lightweight
/// tasks like title generation"). Source: https://opencode.ai/v1/docs/config
const OPENCODE_SLOTS: &[SlotDef] = &[
    SlotDef {
        key: "model",
        label: "Main model",
        description: "Default model for the agent.",
        setting: "model",
        read: &["model"],
        strip: "9hub/",
        uses_default: true,
    },
    SlotDef {
        key: "small_model",
        label: "Small model",
        description: "Lightweight tasks such as session titles.",
        setting: "small_model",
        read: &["small_model"],
        strip: "9hub/",
        uses_default: false,
    },
];

const QWEN_SLOTS: &[SlotDef] = &[SlotDef {
    key: "model",
    label: "Model",
    description: "Default model (`model.name`), added under modelProviders.openai.",
    setting: "model.name",
    read: &["model", "name"],
    strip: "",
    uses_default: true,
}];

const DROID_SLOTS: &[SlotDef] = &[
    SlotDef {
        key: "primary",
        label: "Primary",
        description: "Custom model “9Hub · <model>” in Droid's /model picker.",
        setting: "customModels[id=9hub-primary]",
        read: &["customModels", "[id=9hub-primary]", "model"],
        strip: "",
        uses_default: true,
    },
    SlotDef {
        key: "fast",
        label: "Fast",
        description: "Optional second custom model, e.g. a cheap profile.",
        setting: "customModels[id=9hub-fast]",
        read: &["customModels", "[id=9hub-fast]", "model"],
        strip: "",
        uses_default: false,
    },
    SlotDef {
        key: "strong",
        label: "Strong",
        description: "Optional third custom model, e.g. hub/best.",
        setting: "customModels[id=9hub-strong]",
        read: &["customModels", "[id=9hub-strong]", "model"],
        strip: "",
        uses_default: false,
    },
];

/// Codex CLI top-level `model` in `~/.codex/config.toml`, sent as `model` in
/// every Responses request. Source: https://developers.openai.com/codex/config-reference
const CODEX_SLOTS: &[SlotDef] = &[SlotDef {
    key: "model",
    label: "Model",
    description: "Model Codex sends (top-level `model`); any hub/* profile or provider/model.",
    setting: "model",
    read: &["model"],
    strip: "",
    uses_default: true,
}];

/// Zed `agent` models. Source: https://zed.dev/docs/ai/agent-settings
const ZED_SLOTS: &[SlotDef] = &[
    SlotDef {
        key: "model",
        label: "Default model",
        description: "Model new agent threads start on.",
        setting: "agent.default_model",
        read: &["agent", "default_model", "model"],
        strip: "",
        uses_default: true,
    },
    SlotDef {
        key: "small_model",
        label: "Small model",
        description: "Commit messages and thread titles (otherwise Zed picks).",
        setting: "agent.commit_message_model, agent.thread_summary_model",
        read: &["agent", "commit_message_model", "model"],
        strip: "",
        uses_default: false,
    },
];

const GOOSE_SLOTS: &[SlotDef] = &[SlotDef {
    key: "model",
    label: "Model",
    description: "Model goose sessions use (`GOOSE_MODEL`).",
    setting: "GOOSE_MODEL",
    read: &["GOOSE_MODEL"],
    strip: "",
    uses_default: true,
}];

/// Source: https://aider.chat/docs/config/options.html
const AIDER_SLOTS: &[SlotDef] = &[
    SlotDef {
        key: "model",
        label: "Main model",
        description: "Model for the main chat.",
        setting: "model",
        read: &["model"],
        strip: "openai/",
        uses_default: true,
    },
    SlotDef {
        key: "weak_model",
        label: "Weak model",
        description: "Commit messages and chat history summaries (otherwise the main model).",
        setting: "weak-model",
        read: &["weak-model"],
        strip: "openai/",
        uses_default: false,
    },
];

pub(crate) fn slot_defs(id: &str) -> &'static [SlotDef] {
    match id {
        "claude-code" => CLAUDE_SLOTS,
        "codex" => CODEX_SLOTS,
        "opencode" => OPENCODE_SLOTS,
        "qwen-code" => QWEN_SLOTS,
        "droid" => DROID_SLOTS,
        "zed" => ZED_SLOTS,
        "goose" => GOOSE_SLOTS,
        "aider" => AIDER_SLOTS,
        _ => &[],
    }
}

/// Validate overrides for `id`: known slot keys only, sane model ids.
/// Empty values mean "not set" and are dropped.
fn resolve_overrides(id: &str, opts: &ConnectOptions) -> Result<BTreeMap<String, String>> {
    let slots = slot_defs(id);
    let mut out = BTreeMap::new();
    for (k, v) in &opts.model_overrides {
        let v = v.trim();
        if v.is_empty() {
            continue;
        }
        if !slots.iter().any(|s| s.key == k) {
            let known: Vec<_> = slots.iter().map(|s| s.key).collect();
            return Err(ConnectError::Invalid(if known.is_empty() {
                format!("{id} has no model settings to map")
            } else {
                format!(
                    "unknown model setting `{k}` for {id} (expected one of: {})",
                    known.join(", ")
                )
            }));
        }
        if v.len() > 200
            || v.chars()
                .any(|c| c.is_whitespace() || c.is_control() || c == '"' || c == '\\')
        {
            return Err(ConnectError::Invalid(format!(
                "invalid model id for `{k}`: {v:?}"
            )));
        }
        out.insert(k.clone(), v.to_string());
    }
    Ok(out)
}

// ------------------------------------------------------------ settings ----

/// Claude Code reads `env` from `~/.claude/settings.json`; `ANTHROPIC_BASE_URL`
/// is the gateway root (Claude Code appends `/v1/messages`) and
/// `ANTHROPIC_AUTH_TOKEN` is sent as `Authorization: Bearer`, which also takes
/// precedence over a saved claude.ai login. Without overrides we do NOT set
/// any model variable: Claude Code keeps sending its own `claude-*` names and
/// the hub routes them. Each override sets one documented model env var.
/// Sources: https://code.claude.com/docs/en/llm-gateway-connect ,
/// https://code.claude.com/docs/en/model-config
fn claude_settings_list(hub: &HubEndpoint, ov: &BTreeMap<String, String>) -> Vec<Setting> {
    let mut v = vec![
        Setting {
            path: kp(&["env", "ANTHROPIC_BASE_URL"]),
            value: json!(hub_root(&hub.base_url)),
        },
        Setting {
            path: kp(&["env", "ANTHROPIC_AUTH_TOKEN"]),
            value: json!(hub.api_key),
        },
    ];
    for s in CLAUDE_SLOTS {
        if let Some(m) = ov.get(s.key) {
            v.push(Setting {
                path: kp(s.read),
                value: json!(m),
            });
        }
    }
    v
}

/// Codex CLI `~/.codex/config.toml`: a `[model_providers.<id>]` table plus
/// top-level `model_provider` / `model`. `wire_api = "responses"` is the only
/// supported value (Codex calls `<base_url>/responses`, served by 9Hub's
/// `/v1/responses`); `experimental_bearer_token` inlines the (local-only) key
/// so no shell export of an `env_key` variable is needed.
/// Sources: https://developers.openai.com/codex/config-advanced ,
/// https://developers.openai.com/codex/config-reference ,
/// https://github.com/openai/codex/blob/main/codex-rs/model-provider-info/src/lib.rs
/// (`ModelProviderInfo::experimental_bearer_token`, `WireApi`)
fn codex_settings_list(hub: &HubEndpoint, ov: &BTreeMap<String, String>) -> Vec<Setting> {
    let model = ov.get("model").unwrap_or(&hub.default_model);
    vec![
        Setting {
            path: kp(&["model_provider"]),
            value: json!(PROVIDER_ID),
        },
        Setting {
            path: kp(&["model"]),
            value: json!(model),
        },
        Setting {
            path: kp(&["model_providers", PROVIDER_ID]),
            value: json!({
                "name": "9Hub",
                "base_url": openai_base(hub),
                "wire_api": "responses",
                "experimental_bearer_token": hub.api_key,
            }),
        },
    ]
}

/// OpenCode: custom provider via the AI SDK OpenAI-compatible package.
/// We write the V1 shape (`provider.<id>.npm/options/models`), which OpenCode
/// V2 still reads ("The V1 config format remains supported"), plus `model`
/// and, when mapped, `small_model`.
/// Sources: https://opencode.ai/v1/docs/providers ,
/// https://opencode.ai/v1/docs/config , https://opencode.ai/docs/migrate-v1
fn opencode_settings_list(hub: &HubEndpoint, ov: &BTreeMap<String, String>) -> Vec<Setting> {
    let main = ov.get("model").unwrap_or(&hub.default_model).clone();
    let small = ov.get("small_model").cloned();
    let mut models = serde_json::Map::new();
    for m in std::iter::once(&main).chain(small.as_ref()) {
        models.insert(m.clone(), json!({ "name": format!("9Hub {m}") }));
    }
    let mut v = vec![
        Setting {
            path: kp(&["provider", PROVIDER_ID]),
            value: json!({
                "npm": "@ai-sdk/openai-compatible",
                "name": "9Hub",
                "options": { "baseURL": openai_base(hub), "apiKey": hub.api_key },
                "models": models,
            }),
        },
        Setting {
            path: kp(&["model"]),
            value: json!(format!("{PROVIDER_ID}/{main}")),
        },
    ];
    if let Some(s) = small {
        v.push(Setting {
            path: kp(&["small_model"]),
            value: json!(format!("{PROVIDER_ID}/{s}")),
        });
    }
    v
}

/// Name of the env var (inside Qwen Code's own `settings.json` `env` block)
/// that holds the hub key; `envKey` points at it.
pub const QWEN_KEY_VAR: &str = "NINEHUB_PROXY_KEY";

/// Qwen Code `~/.qwen/settings.json`: an entry in `modelProviders.openai`
/// (`id`, `name`, `baseUrl` = API root without `/chat/completions`, `envKey`),
/// the key in the settings `env` block (lowest-priority key storage),
/// `security.auth.selectedType = "openai"` and `model.name`.
/// Sources: https://qwenlm.github.io/qwen-code-docs/en/users/configuration/model-providers/ ,
/// https://qwenlm.github.io/qwen-code-docs/en/users/configuration/auth/
fn qwen_settings_list(hub: &HubEndpoint, ov: &BTreeMap<String, String>) -> Vec<Setting> {
    let model = ov.get("model").unwrap_or(&hub.default_model).clone();
    vec![
        Setting {
            path: kp(&["security", "auth", "selectedType"]),
            value: json!("openai"),
        },
        Setting {
            path: kp(&["env", QWEN_KEY_VAR]),
            value: json!(hub.api_key),
        },
        Setting {
            path: vec![
                "modelProviders".into(),
                "openai".into(),
                select("id", &model),
            ],
            value: json!({
                "id": model,
                "name": format!("9Hub {model}"),
                "baseUrl": openai_base(hub),
                "envKey": QWEN_KEY_VAR,
            }),
        },
        Setting {
            path: kp(&["model", "name"]),
            value: json!(model),
        },
    ]
}

/// Factory Droid `~/.factory/settings.json` `customModels` entries
/// (`model`, `displayName`, `baseUrl`, `apiKey`, `provider`, optional `id`).
/// `provider: "anthropic"` talks Anthropic Messages to the hub root.
/// Source: https://docs.factory.ai/model-independence/byok
fn droid_settings_list(hub: &HubEndpoint, ov: &BTreeMap<String, String>) -> Vec<Setting> {
    DROID_SLOTS
        .iter()
        .filter_map(|s| {
            let model = match ov.get(s.key) {
                Some(m) => m.clone(),
                None if s.uses_default => hub.default_model.clone(),
                None => return None,
            };
            let id = format!("9hub-{}", s.key);
            Some(Setting {
                path: vec!["customModels".into(), select("id", &id)],
                value: json!({
                    "id": id,
                    "model": model,
                    "displayName": format!("9Hub · {model}"),
                    "provider": "anthropic",
                    "baseUrl": hub_root(&hub.base_url),
                    "apiKey": hub.api_key,
                }),
            })
        })
        .collect()
}

/// DeepSeek Harness `$DSH_HOME/.env`. Its DeepSeek route (`deepseek-official`)
/// takes its base URL from `$DEEPSEEK_BASE_URL` (a Messages root; it appends
/// `/v1/messages`) and its key from `DEEPSEEK_API_KEY` (sent as `x-api-key`).
/// dsh has no model variable: it keeps sending `deepseek-flash` /
/// `deepseek-v4-pro`, which the router resolves (or a hub `model_map` maps).
/// Sources: https://github.com/deepseek-ai/deepseek-harness/blob/main/packages/llm/llm-deepseek/README.md ,
/// https://github.com/deepseek-ai/deepseek-harness/blob/main/packages/boot/app-boot/README.md ,
/// https://github.com/deepseek-ai/deepseek-harness/blob/main/packages/credentials/credentials-local/README.md
fn dsh_settings_list(hub: &HubEndpoint) -> Vec<Setting> {
    vec![
        Setting {
            path: kp(&["DEEPSEEK_BASE_URL"]),
            value: json!(hub_root(&hub.base_url)),
        },
        Setting {
            path: kp(&["DEEPSEEK_API_KEY"]),
            value: json!(hub.api_key),
        },
    ]
}

/// A key saved on dsh's Models page lives under `refs` in
/// `$DSH_HOME/.credentials.yaml` and outranks every environment layer.
fn dsh_has_saved_key(env: &Env) -> bool {
    fsutil::read_opt(&dsh_home(env).join(".credentials.yaml"))
        .ok()
        .flatten()
        .is_some_and(|t| {
            t.lines()
                .any(|l| l.trim_start().starts_with("DEEPSEEK_API_KEY:"))
        })
}

/// Provider name inside Zed (also what users see in its model picker).
pub const ZED_PROVIDER: &str = "9Hub";

/// Context window we declare to tools that require one. The hub's profiles
/// route to different models; this is the smallest window common to current
/// coding models, so a tool compacts early rather than overflowing.
const CONTEXT_WINDOW: u32 = 128_000;

/// Zed `settings.json`: an OpenAI-compatible provider plus the agent's default
/// model. Zed never reads API keys from this file (only its LLM provider
/// settings, which use the system keychain, or an environment variable), so
/// the user pastes the key once.
/// Sources: https://zed.dev/docs/ai/use-api-access ,
/// https://zed.dev/docs/ai/agent-settings
fn zed_settings_list(hub: &HubEndpoint, ov: &BTreeMap<String, String>) -> Vec<Setting> {
    let main = ov.get("model").unwrap_or(&hub.default_model);
    let small = ov.get("small_model");
    let mut models = vec![main];
    models.extend(small.filter(|s| *s != main));
    let choice = |m: &String| json!({ "provider": ZED_PROVIDER, "model": m });
    let mut v = vec![
        Setting {
            path: kp(&["language_models", "openai_compatible", ZED_PROVIDER]),
            value: json!({
                "api_url": openai_base(hub),
                "available_models": models
                    .iter()
                    .map(|m| json!({
                        "name": m,
                        "display_name": format!("9Hub {m}"),
                        "max_tokens": CONTEXT_WINDOW,
                    }))
                    .collect::<Vec<_>>(),
            }),
        },
        Setting {
            path: kp(&["agent", "default_model"]),
            value: choice(main),
        },
    ];
    if let Some(s) = small {
        for key in ["commit_message_model", "thread_summary_model"] {
            v.push(Setting {
                path: kp(&["agent", key]),
                value: choice(s),
            });
        }
    }
    v
}

/// Goose provider id: the `name` and file stem of our custom provider.
pub const GOOSE_PROVIDER: &str = "custom_9hub";

/// Goose `config.yaml`: which provider and model sessions use.
fn goose_settings_list(hub: &HubEndpoint, ov: &BTreeMap<String, String>) -> Vec<Setting> {
    vec![
        Setting {
            path: kp(&["GOOSE_PROVIDER"]),
            value: json!(GOOSE_PROVIDER),
        },
        Setting {
            path: kp(&["GOOSE_MODEL"]),
            value: json!(ov.get("model").unwrap_or(&hub.default_model)),
        },
    ]
}

/// Goose `custom_providers/custom_9hub.json`. Goose looks `api_key_env` up in
/// the environment or the system keyring, which we do not touch; the key goes
/// in a static `Authorization` header instead (`requires_auth: false` stops
/// goose from asking for one).
/// Source: https://block.github.io/goose/docs/getting-started/providers
/// ("Configure Custom Provider")
fn goose_provider_json(hub: &HubEndpoint, ov: &BTreeMap<String, String>) -> String {
    let v = json!({
        "name": GOOSE_PROVIDER,
        "engine": "openai",
        "display_name": "9Hub",
        "description": "Local 9Hub router",
        "api_key_env": "",
        "base_url": openai_base(hub),
        "models": [{
            "name": ov.get("model").unwrap_or(&hub.default_model),
            "context_limit": CONTEXT_WINDOW,
        }],
        "headers": { "Authorization": format!("Bearer {}", hub.api_key) },
        "supports_streaming": true,
        "requires_auth": false,
    });
    format!("{v:#}\n")
}

/// Aider `~/.aider.conf.yml`. The `openai/` prefix selects the
/// OpenAI-compatible client. Aider has no metadata for hub models and would
/// offer to open a help page at every start, hence `show-model-warnings`.
/// Sources: https://aider.chat/docs/llms/openai-compat.html ,
/// https://aider.chat/docs/config/options.html
fn aider_settings_list(hub: &HubEndpoint, ov: &BTreeMap<String, String>) -> Vec<Setting> {
    let set = |key: &str, value: serde_json::Value| Setting {
        path: kp(&[key]),
        value,
    };
    let main = ov.get("model").unwrap_or(&hub.default_model);
    let mut v = vec![
        set("openai-api-base", json!(openai_base(hub))),
        set("openai-api-key", json!(hub.api_key)),
        set("model", json!(format!("openai/{main}"))),
    ];
    if let Some(w) = ov.get("weak_model") {
        v.push(set("weak-model", json!(format!("openai/{w}"))));
    }
    v.push(set("show-model-warnings", json!(false)));
    v
}

// ------------------------------------------------------------ auto set ----

/// Auto-configurable target: file, format and desired settings.
struct Auto {
    file: PathBuf,
    format: Format,
    settings: Vec<Setting>,
    /// A second file that is entirely ours (path, contents).
    owned: Option<(PathBuf, String)>,
}

fn auto_target(
    env: &Env,
    id: &str,
    hub: &HubEndpoint,
    ov: &BTreeMap<String, String>,
) -> Option<Auto> {
    let json_auto = |file: PathBuf, settings: Vec<Setting>| Auto {
        file,
        format: Format::Json,
        settings,
        owned: None,
    };
    match id {
        "claude-code" => Some(json_auto(
            claude_settings(env),
            claude_settings_list(hub, ov),
        )),
        "codex" => Some(codex_auto(env, hub, ov)),
        "opencode" => Some(json_auto(
            opencode_config(env),
            opencode_settings_list(hub, ov),
        )),
        "qwen-code" => Some(json_auto(qwen_settings(env), qwen_settings_list(hub, ov))),
        "droid" => Some(json_auto(droid_settings(env), droid_settings_list(hub, ov))),
        "deepseek-harness" => Some(Auto {
            file: dsh_env_file(env),
            format: Format::Dotenv,
            settings: dsh_settings_list(hub),
            owned: None,
        }),
        "zed" => Some(Auto {
            file: zed_settings(env),
            format: Format::Jsonc,
            settings: zed_settings_list(hub, ov),
            owned: None,
        }),
        "goose" => Some(Auto {
            file: goose_config(env),
            format: Format::Yaml,
            settings: goose_settings_list(hub, ov),
            owned: Some((goose_provider_file(env), goose_provider_json(hub, ov))),
        }),
        "aider" => Some(Auto {
            file: aider_config(env),
            format: Format::Yaml,
            settings: aider_settings_list(hub, ov),
            owned: None,
        }),
        _ => None,
    }
}

fn codex_auto(env: &Env, hub: &HubEndpoint, ov: &BTreeMap<String, String>) -> Auto {
    Auto {
        file: codex_config(env),
        format: Format::Toml,
        settings: codex_settings_list(hub, ov),
        owned: None,
    }
}

/// File + format for disconnect (no hub needed).
fn auto_file(env: &Env, id: &str) -> Option<(PathBuf, Format)> {
    match id {
        "claude-code" => Some((claude_settings(env), Format::Json)),
        "codex" => Some((codex_config(env), Format::Toml)),
        "opencode" => Some((opencode_config(env), Format::Json)),
        "qwen-code" => Some((qwen_settings(env), Format::Json)),
        "droid" => Some((droid_settings(env), Format::Json)),
        "deepseek-harness" => Some((dsh_env_file(env), Format::Dotenv)),
        "zed" => Some((zed_settings(env), Format::Jsonc)),
        "goose" => Some((goose_config(env), Format::Yaml)),
        "aider" => Some((aider_config(env), Format::Yaml)),
        _ => None,
    }
}

/// Settings rendered as a JSON document, for copy-paste instructions.
fn json_snippet(settings: &[Setting]) -> String {
    let mut d = match JsonDoc::parse("", "<snippet>") {
        Ok(d) => d,
        Err(_) => return String::new(),
    };
    let mut st = State::default();
    if doc::apply(&mut d, "<snippet>", settings, &mut st).is_err() {
        return String::new();
    }
    d.render().trim_end().to_string()
}

/// Top-level YAML settings, for copy-paste instructions.
fn yaml_snippet(settings: &[Setting]) -> String {
    settings
        .iter()
        .map(|s| format!("{}: {}", s.path.join("."), s.value))
        .collect::<Vec<_>>()
        .join("\n")
}

// -------------------------------------------------------- instructions ----

fn instructions(id: &str, hub: &HubEndpoint, ov: &BTreeMap<String, String>) -> String {
    let base = openai_base(hub);
    let root = hub_root(&hub.base_url);
    let key = &hub.api_key;
    let model = &hub.default_model;
    match id {
        "claude-code" => format!(
            "Run `9hub connect claude-code`, or merge this into ~/.claude/settings.json:\n{}\n\
             Then restart `claude` and check `/status` shows the Anthropic base URL {root}. \
             Without model mappings Claude Code keeps its own claude-* model names and 9Hub routes \
             them; a mapping makes that tier (opus / sonnet / haiku) request the 9Hub model you chose. \
             (Docs: https://code.claude.com/docs/en/llm-gateway-connect , \
             https://code.claude.com/docs/en/model-config)",
            json_snippet(&claude_settings_list(hub, ov))
        ),
        "codex" => format!(
            "Run `9hub connect codex`, or add this to ~/.codex/config.toml (top-level keys above \
             the first [table]):\n\
             model_provider = \"{id}\"\nmodel = \"{codex_model}\"\n\n[model_providers.{id}]\nname = \"9Hub\"\n\
             base_url = \"{base}\"\nwire_api = \"responses\"\nexperimental_bearer_token = \"{key}\"\n\
             Codex talks to 9Hub over the OpenAI Responses API (/v1/responses) and 9Hub routes \
             each request to any provider. Restart `codex` afterwards. \
             (Docs: https://developers.openai.com/codex/config-advanced , \
             https://developers.openai.com/codex/config-reference)",
            id = PROVIDER_ID,
            codex_model = ov.get("model").unwrap_or(model),
        ),
        "opencode" => format!(
            "Run `9hub connect opencode`, or merge this into ~/.config/opencode/opencode.json:\n{}\n\
             (Docs: https://opencode.ai/v1/docs/providers)",
            json_snippet(&opencode_settings_list(hub, ov))
        ),
        "qwen-code" => format!(
            "Run `9hub connect qwen-code`, or merge this into ~/.qwen/settings.json:\n{}\n\
             Then restart `qwen`; `/model` lists the 9Hub entry. \
             (Docs: https://qwenlm.github.io/qwen-code-docs/en/users/configuration/model-providers/)",
            json_snippet(&qwen_settings_list(hub, ov))
        ),
        "droid" => format!(
            "Run `9hub connect droid`, or add these entries to the customModels array in \
             ~/.factory/settings.json:\n{}\n\
             Then pick “9Hub · …” with `/model` in droid. \
             (Docs: https://docs.factory.ai/model-independence/byok)",
            json_snippet(&droid_settings_list(hub, ov))
        ),
        "deepseek-harness" => format!(
            "Run `9hub connect deepseek-harness` (or `9hub connect dsh`), or add these lines to \
             ~/.dsh/.env ($DSH_HOME/.env if you set DSH_HOME):\n\
             DEEPSEEK_BASE_URL={root}\nDEEPSEEK_API_KEY={key}\n\
             Then restart `dsh web` or the desktop app. dsh's DeepSeek route sends Anthropic Messages \
             to {root}/v1/messages and keeps its own model names (deepseek-flash, deepseek-v4-pro); \
             9Hub routes them, or add a model_map such as \"deepseek-*\" = \"hub/best\". A key saved on \
             dsh's Settings → Models page or an exported DEEPSEEK_API_KEY wins over this file: clear it \
             (Clear API key) or unset it. DeepSeek account sign-in does not work while connected. \
             (Docs: https://github.com/deepseek-ai/deepseek-harness/blob/main/packages/llm/llm-deepseek/README.md)"
        ),
        "cline" => format!(
            "In Cline, open Settings (gear icon) and set:\n\
             - API Provider: OpenAI Compatible\n\
             - Base URL: {base}\n\
             - API Key: {key}\n\
             - Model ID: {model}  (or any hub/* profile, or a concrete model name)\n\
             Cline keeps these in VS Code's storage, so 9Hub cannot set them for you. \
             To disconnect, switch the API Provider back. \
             (Docs: https://docs.cline.bot/provider-config/openai-compatible)"
        ),
        "kilo-code" => format!(
            "In Kilo Code, open Settings → Providers → Custom provider and set:\n\
             - Provider ID: 9hub\n\
             - Display name: 9Hub\n\
             - Provider API: OpenAI Compatible\n\
             - Base URL: {base}\n\
             - API key: {key}\n\
             - Models: {model}  (add more: any hub/* profile or provider/model)\n\
             Kilo Code keeps these in its own settings, so 9Hub cannot set them for you. \
             (Docs: https://kilo.ai/docs/providers/openai-compatible)"
        ),
        "roo-code" => format!(
            "In Roo Code, open Settings (gear icon) and set:\n\
             - API Provider: OpenAI Compatible\n\
             - Base URL: {base}\n\
             - API Key: {key}\n\
             - Model: {model}  (or any hub/* profile, or provider/model)\n\
             Roo Code keeps these in VS Code's storage, so 9Hub cannot set them for you. \
             (Docs: https://docs.roocode.com/providers/openai-compatible)"
        ),
        "continue" => format!(
            "Add this model to ~/.continue/config.yaml (if the file already exists, add only the \
             entry under `models:`):\n\
             name: 9Hub\nversion: 1.0.0\nschema: v1\nmodels:\n  - name: 9Hub {model}\n    provider: openai\n    \
             model: {model}\n    apiBase: {base}\n    apiKey: {key}\n    roles:\n      - chat\n      - edit\n      - apply\n\
             Repeat the entry for other hub/* profiles. Continue reloads the file on save. \
             (Docs: https://docs.continue.dev/customize/model-providers/top-level/openai)"
        ),
        "zed" => format!(
            "1. Run `9hub connect zed`, or merge this into Zed's settings.json (Zed: Open Settings File):\n{}\n\
             2. In Zed, open Settings → AI → LLM Providers → {ZED_PROVIDER} and paste this API key once:\n{key}\n\
             Zed keeps keys in the system keychain and never reads them from settings.json, so 9Hub \
             cannot do step 2 for you. \
             (Docs: https://zed.dev/docs/ai/use-api-access)",
            json_snippet(&zed_settings_list(hub, ov))
        ),
        "crush" => format!(
            "Add to ~/.config/crush/crushrc:\n\
             provider add 9hub --type completions --base-url \"{base}\" --api-key \"{key}\"\n\
             model add 9hub/{model} --name \"9Hub {model}\" --context-window 128000 --default-max-tokens 8192\n\
             Then press ctrl+l in crush and pick the 9Hub model. \
             (Docs: https://github.com/charmbracelet/crush#custom-providers)"
        ),
        "goose" => format!(
            "Run `9hub connect goose`, or save this as ~/.config/goose/custom_providers/{GOOSE_PROVIDER}.json \
             (Windows: %APPDATA%\\Block\\goose\\config\\custom_providers):\n{}\
             and set these in config.yaml one folder up:\n{}\n\
             Then start a new goose session. An exported GOOSE_PROVIDER or GOOSE_MODEL wins over the file. \
             (Docs: https://block.github.io/goose/docs/getting-started/providers)",
            goose_provider_json(hub, ov),
            yaml_snippet(&goose_settings_list(hub, ov)),
        ),
        "aider" => format!(
            "Run `9hub connect aider`, or put this in ~/.aider.conf.yml:\n{}\n\
             The openai/ prefix tells aider the endpoint is OpenAI-compatible. A repo's own \
             .aider.conf.yml and AIDER_* variables win over this file. \
             (Docs: https://aider.chat/docs/llms/openai-compat.html , https://aider.chat/docs/config/aider_conf.html)",
            yaml_snippet(&aider_settings_list(hub, ov))
        ),
        _ => format!(
            "Cursor is not supported in 9Hub v0.1. Cursor sends requests for custom models \
             (\"Override OpenAI Base URL\") from Cursor's own servers, not from your computer, so \
             this hub at {base} is not reachable from Cursor.\n\
             Exposing 9Hub to the internet (a tunnel or a public address) is not supported and not \
             recommended: only the /v1 proxy key would be exposed (the admin API stays local), but \
             anyone who obtains that key can spend your provider credits, and abuse or runaway costs \
             are hard to notice.\n\
             Use Cline, OpenCode or Claude Code instead: they call 9Hub directly from your machine \
             (`9hub connect cline`, `9hub connect opencode`, `9hub connect claude-code`)."
        ),
    }
}

fn manual_disconnect_hint(id: &str) -> &'static str {
    match id {
        "cline" | "roo-code" => "in its settings, switch the API Provider back to your previous provider",
        "kilo-code" => "remove the 9hub custom provider in Kilo Code's settings",
        "continue" => "remove the 9Hub entries from ~/.continue/config.yaml",
        "crush" => "remove the `provider add 9hub` and `model add 9hub/…` lines from ~/.config/crush/crushrc",
        "cursor" => "in Cursor Settings -> Models, turn off \"Override OpenAI Base URL\" and remove the custom model",
        _ => "remove the `model_provider = \"9hub\"` line and the [model_providers.9hub] table from ~/.codex/config.toml",
    }
}

// ----------------------------------------------------------- detection ----

fn ext_dirs(env: &Env) -> [PathBuf; 2] {
    [
        env.home.join(".vscode").join("extensions"),
        env.home.join(".cursor").join("extensions"),
    ]
}

fn has_extension(env: &Env, prefix: &str) -> bool {
    ext_dirs(env).iter().any(|d| dir_has_prefix(d, prefix))
}

fn detected(env: &Env, id: &str) -> bool {
    let h = &env.home;
    let cfg = h.join(".config");
    match id {
        "claude-code" => {
            h.join(".claude").is_dir()
                || h.join(".claude.json").is_file()
                || env.find_binary("claude").is_some()
        }
        "codex" => h.join(".codex").is_dir() || env.find_binary("codex").is_some(),
        "opencode" => {
            opencode_dir(env).is_dir()
                || h.join(".local").join("share").join("opencode").is_dir()
                || env.find_binary("opencode").is_some()
        }
        "qwen-code" => h.join(".qwen").is_dir() || env.find_binary("qwen").is_some(),
        "droid" => h.join(".factory").is_dir() || env.find_binary("droid").is_some(),
        "deepseek-harness" => dsh_home(env).is_dir() || env.find_binary("dsh").is_some(),
        "cline" => h.join(".cline").is_dir() || has_extension(env, "saoudrizwan.claude-dev"),
        "kilo-code" => {
            has_extension(env, "kilocode.kilo-code") || env.find_binary("kilo").is_some()
        }
        "roo-code" => has_extension(env, "rooveterinaryinc.roo-cline"),
        "continue" => h.join(".continue").is_dir() || has_extension(env, "continue.continue"),
        "zed" => {
            zed_dir(env).is_dir()
                || env.find_binary("zed").is_some()
                || env.find_binary("zeditor").is_some()
        }
        "crush" => cfg.join("crush").is_dir() || env.find_binary("crush").is_some(),
        "goose" => goose_dir(env).is_dir() || env.find_binary("goose").is_some(),
        "aider" => h.join(".aider.conf.yml").is_file() || env.find_binary("aider").is_some(),
        "cursor" => h.join(".cursor").is_dir() || env.find_binary("cursor").is_some(),
        _ => false,
    }
}

/// Config files of manual clients that we can read (never write) to tell
/// whether the user already pasted the hub URL.
fn manual_config_files(env: &Env, id: &str) -> Vec<PathBuf> {
    let cfg = env.home.join(".config");
    match id {
        "continue" => vec![env.home.join(".continue").join("config.yaml")],
        "crush" => vec![
            cfg.join("crush").join("crushrc"),
            cfg.join("crush").join("crush.json"),
        ],
        _ => Vec::new(),
    }
}

/// `host:port` spellings of this hub that a config file may contain.
fn hub_authorities(hub: &HubEndpoint) -> Vec<String> {
    let root = hub_root(&hub.base_url);
    let auth = root
        .split_once("://")
        .map_or(root.as_str(), |(_, a)| a)
        .to_ascii_lowercase();
    let mut v = vec![auth.clone()];
    if let Some(port) = auth.strip_prefix("127.0.0.1:") {
        v.push(format!("localhost:{port}"));
    }
    v
}

fn file_mentions_hub(file: &Path, hub: &HubEndpoint) -> bool {
    let Ok(Some(text)) = fsutil::read_opt(file) else {
        return false;
    };
    let text = text.to_ascii_lowercase();
    hub_authorities(hub)
        .iter()
        .any(|a| text.contains(a.as_str()))
}

fn connected(env: &Env, id: &str, hub: &HubEndpoint) -> bool {
    let check = |file: PathBuf, format: Format, path: &[&str]| -> bool {
        load_doc(format, &file)
            .and_then(|d| d.get_str(&kp(path)))
            .is_some_and(|u| points_to_hub(&u, hub))
    };
    match id {
        "claude-code" => check(
            claude_settings(env),
            Format::Json,
            &["env", "ANTHROPIC_BASE_URL"],
        ),
        "codex" => {
            let file = codex_config(env);
            load_doc(Format::Toml, &file)
                .and_then(|d| d.get_str(&kp(&["model_provider"])))
                .is_some_and(|p| p == PROVIDER_ID)
                && check(
                    file,
                    Format::Toml,
                    &["model_providers", PROVIDER_ID, "base_url"],
                )
        }
        "opencode" => check(
            opencode_config(env),
            Format::Json,
            &["provider", PROVIDER_ID, "options", "baseURL"],
        ),
        "qwen-code" => {
            let Some(d) = load_doc(Format::Json, &qwen_settings(env)) else {
                return false;
            };
            d.get_str(&kp(&["model", "name"])).is_some_and(|m| {
                d.get_str(&[
                    "modelProviders".into(),
                    "openai".into(),
                    select("id", &m),
                    "baseUrl".into(),
                ])
                .is_some_and(|u| points_to_hub(&u, hub))
            })
        }
        "droid" => check(
            droid_settings(env),
            Format::Json,
            &["customModels", "[id=9hub-primary]", "baseUrl"],
        ),
        "deepseek-harness" => check(dsh_env_file(env), Format::Dotenv, &["DEEPSEEK_BASE_URL"]),
        "zed" => check(
            zed_settings(env),
            Format::Jsonc,
            &[
                "language_models",
                "openai_compatible",
                ZED_PROVIDER,
                "api_url",
            ],
        ),
        "goose" => {
            let Some(d) = load_doc(Format::Yaml, &goose_config(env)) else {
                return false;
            };
            match d.get_str(&kp(&["GOOSE_PROVIDER"])).as_deref() {
                Some(GOOSE_PROVIDER) => {
                    check(goose_provider_file(env), Format::Json, &["base_url"])
                }
                // Set up by hand with goose's built-in OpenAI provider.
                Some("openai") => d
                    .get_str(&kp(&["OPENAI_HOST"]))
                    .is_some_and(|u| points_to_hub(&u, hub)),
                _ => false,
            }
        }
        "aider" => check(aider_config(env), Format::Yaml, &["openai-api-base"]),
        // Cline/Kilo/Roo/Cursor keep settings in app storage we do not read.
        other => manual_config_files(env, other)
            .iter()
            .any(|f| file_mentions_hub(f, hub)),
    }
}

pub fn info(env: &Env, id: &str, hub: &HubEndpoint) -> Option<ClientInfo> {
    let d = def(id)?;
    let auto = auto_file(env, id);
    let config_path = auto
        .as_ref()
        .map(|(f, _)| f.clone())
        .or_else(|| manual_config_files(env, id).into_iter().next());
    Some(ClientInfo {
        id: id.to_string(),
        name: d.name.to_string(),
        detected: detected(env, id),
        connected: connected(env, id, hub),
        mode: if auto.is_some() { "auto" } else { "manual" }.to_string(),
        config_path: config_path.map(|p| p.display().to_string()),
        instructions: instructions(id, hub, &BTreeMap::new()),
        description: d.description.to_string(),
        docs_url: d.docs.to_string(),
        mappable: !slot_defs(id).is_empty(),
    })
}

/// Zed rewrites `agent.default_model` when the user picks a model in its
/// panel; a model of another provider is not one of our mappings.
fn zed_choice_is_ours(d: &dyn ConfigDoc, model_path: &[String]) -> bool {
    let mut p = model_path.to_vec();
    p.pop();
    p.push("provider".into());
    d.get_str(&p).as_deref() == Some(ZED_PROVIDER)
}

/// Full view of one client: info plus its model settings and their current
/// values (read from the client's own config).
pub fn details(env: &Env, id: &str, hub: &HubEndpoint) -> Result<ClientDetails> {
    let mut info = info(env, id, hub).ok_or_else(|| ConnectError::UnknownClient(id.to_string()))?;
    let d = def(id).ok_or_else(|| ConnectError::UnknownClient(id.to_string()))?;
    let file = auto_file(env, id);
    let doc = file.as_ref().and_then(|(f, fmt)| load_doc(*fmt, f));
    let state = file
        .as_ref()
        .and_then(|(f, _)| doc::State::load(f).ok().flatten());
    let mut current = BTreeMap::new();
    let slots: Vec<ModelSlot> = slot_defs(id)
        .iter()
        .map(|s| {
            let path = kp(s.read);
            let raw = doc
                .as_ref()
                .filter(|d| id != "zed" || zed_choice_is_ours(d.as_ref(), &path))
                .and_then(|d| d.get_str(&path));
            let value = raw.map(|v| v.strip_prefix(s.strip).map(str::to_string).unwrap_or(v));
            // Droid reads the model inside the entry we manage; others the key itself.
            let managed = state.as_ref().is_some_and(|st| {
                st.entries
                    .iter()
                    .any(|e| path.starts_with(&e.path) && !e.path.is_empty())
            });
            if info.connected && managed {
                if let Some(v) = &value {
                    current.insert(s.key.to_string(), v.clone());
                }
            }
            ModelSlot {
                key: s.key.to_string(),
                label: s.label.to_string(),
                description: s.description.to_string(),
                setting: s.setting.to_string(),
                default: s.uses_default.then(|| hub.default_model.clone()),
                value,
                managed,
            }
        })
        .collect();
    // Instructions reflect the mapping that is applied now.
    info.instructions = instructions(id, hub, &current);
    Ok(ClientDetails {
        info,
        protocol: d.protocol.as_str().to_string(),
        endpoint: match d.protocol {
            Protocol::Anthropic => hub_root(&hub.base_url),
            Protocol::OpenAi => openai_base(hub),
        },
        slots,
        model_overrides: current,
    })
}

/// Copy-paste instructions for `id` with `opts` applied (nothing is written).
pub fn preview(id: &str, hub: &HubEndpoint, opts: &ConnectOptions) -> Result<String> {
    def(id).ok_or_else(|| ConnectError::UnknownClient(id.to_string()))?;
    let ov = resolve_overrides(id, opts)?;
    Ok(instructions(id, hub, &ov))
}

// ------------------------------------------------------ connect/revert ----

pub fn connect(
    env: &Env,
    id: &str,
    hub: &HubEndpoint,
    opts: &ConnectOptions,
) -> Result<ConnectReport> {
    let name = display_name(id).ok_or_else(|| ConnectError::UnknownClient(id.to_string()))?;
    let ov = resolve_overrides(id, opts)?;
    let Some(target) = auto_target(env, id, hub, &ov) else {
        return Err(ConnectError::Manual(
            name.to_string(),
            instructions(id, hub, &ov),
        ));
    };
    let mut report = apply_to_file(id, &target)?;
    let file = target.file.display();
    let mapped = if ov.is_empty() {
        String::new()
    } else {
        format!(
            " Model mapping: {}.",
            ov.iter()
                .map(|(k, v)| format!("{k} → {v}"))
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    report.message = match id {
        "claude-code" => {
            let mut m = format!(
                "Claude Code now uses 9Hub at {} (env in {file}).{mapped} Restart running `claude` sessions; \
                 `/status` should show the 9Hub base URL. Revert with `9hub disconnect claude-code`.",
                hub_root(&hub.base_url)
            );
            let has_api_key = load_doc(Format::Json, &target.file)
                .is_some_and(|d| d.exists(&kp(&["env", "ANTHROPIC_API_KEY"])));
            if has_api_key {
                m.push_str(
                    " Note: env.ANTHROPIC_API_KEY is also set in that file; Claude Code may warn about \
                     two credentials -- remove it if requests fail with 401.",
                );
            }
            m
        }
        "codex" => format!(
            "Codex CLI now uses 9Hub provider \"{PROVIDER_ID}\" with model {} over the Responses API \
             ({file}).{mapped} Restart running `codex` sessions. Revert with `9hub disconnect codex`.",
            ov.get("model").unwrap_or(&hub.default_model)
        ),
        "opencode" => format!(
            "OpenCode now has provider \"{PROVIDER_ID}\" and default model {PROVIDER_ID}/{} ({file}).{mapped} \
             Revert with `9hub disconnect opencode`.",
            ov.get("model").unwrap_or(&hub.default_model)
        ),
        "deepseek-harness" => {
            let mut m = format!(
                "DeepSeek Harness now uses 9Hub at {} (DEEPSEEK_BASE_URL and DEEPSEEK_API_KEY in {file}). \
                 Restart `dsh web` or the desktop app. Revert with `9hub disconnect deepseek-harness`.",
                hub_root(&hub.base_url)
            );
            if dsh_has_saved_key(env) {
                m.push_str(
                    " Note: a DEEPSEEK_API_KEY is saved in ~/.dsh/.credentials.yaml and wins over .env; \
                     clear it on dsh's Settings → Models page (Clear API key) or requests fail with 401.",
                );
            }
            m
        }
        "zed" => format!(
            "Zed now has provider \"{ZED_PROVIDER}\" and uses it for the agent ({file}).{mapped} One step left, once: \
             in Zed open Settings → AI → LLM Providers → {ZED_PROVIDER} and paste your hub key \
             (`9hub key --show`). Revert with `9hub disconnect zed`; the key stays in your system \
             keychain until you remove it there.",
        ),
        "goose" => format!(
            "Goose now uses 9Hub as provider \"{GOOSE_PROVIDER}\" with model {} ({file}).{mapped} Start a new \
             goose session. Revert with `9hub disconnect goose`.",
            ov.get("model").unwrap_or(&hub.default_model)
        ),
        "aider" => format!(
            "Aider now uses 9Hub with model openai/{} ({file}).{mapped} Restart running `aider` sessions. A \
             repo's own .aider.conf.yml wins over this file. Revert with `9hub disconnect aider`.",
            ov.get("model").unwrap_or(&hub.default_model)
        ),
        _ => format!("{name} now uses 9Hub ({file}).{mapped} Revert with `9hub disconnect {id}`."),
    };
    if report.changed_files.is_empty() {
        report.message = format!(
            "{name} is already connected to 9Hub; nothing changed. {}",
            report.message
        );
    }
    Ok(report)
}

pub fn disconnect(env: &Env, id: &str) -> Result<ConnectReport> {
    let name = display_name(id).ok_or_else(|| ConnectError::UnknownClient(id.to_string()))?;
    let Some((file, format)) = auto_file(env, id) else {
        return Err(ConnectError::Manual(
            name.to_string(),
            format!("To disconnect, {}.", manual_disconnect_hint(id)),
        ));
    };
    let mut report = revert_file(id, &file, format)?;
    report.message = if report.changed_files.is_empty() {
        format!("{name} was not connected by 9Hub; nothing changed.")
    } else {
        format!(
            "{name} no longer uses 9Hub; previous settings restored in {}.",
            file.display()
        )
    };
    Ok(report)
}

fn apply_to_file(id: &str, target: &Auto) -> Result<ConnectReport> {
    let file = &target.file;
    let original = fsutil::read_opt(file)?;
    // Parse first: an unreadable user file is never touched.
    let mut d = parse_doc(target.format, original.as_deref().unwrap_or(""), file)?;
    let prev_state = doc::State::load(file)?;
    let mut state = prev_state.clone().unwrap_or_else(|| State {
        version: 1,
        client: id.to_string(),
        created_file: original.is_none() && target.format.removes_created_file(),
        ..State::default()
    });
    let owned_before = match &target.owned {
        Some((path, _)) => {
            let before = fsutil::read_opt(path)?;
            if !state.owned.iter().any(|o| &o.path == path) {
                state.owned.push(doc::OwnedPrev {
                    path: path.clone(),
                    previous: before.clone(),
                });
            }
            before
        }
        None => None,
    };
    // A re-connect with fewer model overrides undoes the dropped ones first.
    doc::prune_stale(d.as_mut(), &target.settings, &mut state)?;
    doc::apply(
        d.as_mut(),
        &file.display().to_string(),
        &target.settings,
        &mut state,
    )?;
    let rendered = d.render();

    let mut report = ConnectReport {
        client: id.to_string(),
        ..ConnectReport::default()
    };
    let file_changed = original.as_deref() != Some(rendered.as_str());
    if prev_state.as_ref() != Some(&state) {
        state.save(file)?;
    }
    // Before the main file, which starts referring to it.
    if let Some((path, contents)) = &target.owned {
        if owned_before.as_ref() != Some(contents) {
            if let Some(bak) = fsutil::backup_once(path)? {
                report.backups.push(bak.display().to_string());
            }
            fsutil::write_atomic(path, contents)?;
            report.changed_files.push(path.display().to_string());
        }
    }
    if file_changed {
        if let Some(bak) = fsutil::backup_once(file)? {
            report.backups.push(bak.display().to_string());
        }
        fsutil::write_atomic(file, &rendered)?;
        report.changed_files.push(file.display().to_string());
    }
    Ok(report)
}

fn revert_file(id: &str, file: &Path, format: Format) -> Result<ConnectReport> {
    let mut report = ConnectReport {
        client: id.to_string(),
        ..ConnectReport::default()
    };
    let Some(state) = doc::State::load(file)? else {
        return Ok(report);
    };
    let state_file = fsutil::state_path(file);
    let Some(original) = fsutil::read_opt(file)? else {
        // Config file is gone: nothing of ours left to remove in it.
        revert_owned(&state, &mut report)?;
        std::fs::remove_file(&state_file)?;
        return Ok(report);
    };
    let mut d = parse_doc(format, &original, file)?;
    doc::revert(d.as_mut(), &state)?;
    let rendered = d.render();
    if state.created_file && d.container_is_empty(&[]) {
        // We created the file and nothing else was added to it.
        std::fs::remove_file(file)?;
        report.changed_files.push(file.display().to_string());
    } else if rendered != original {
        if let Some(bak) = fsutil::backup_once(file)? {
            report.backups.push(bak.display().to_string());
        }
        fsutil::write_atomic(file, &rendered)?;
        report.changed_files.push(file.display().to_string());
    }
    revert_owned(&state, &mut report)?;
    std::fs::remove_file(&state_file)?;
    // Report the state removal so callers can see we cleaned up.
    if report.changed_files.is_empty() {
        report.changed_files.push(state_file.display().to_string());
    }
    Ok(report)
}

/// Put back (or delete) the files that were entirely ours.
fn revert_owned(state: &State, report: &mut ConnectReport) -> Result<()> {
    for o in &state.owned {
        let now = fsutil::read_opt(&o.path)?;
        if now == o.previous {
            continue;
        }
        match &o.previous {
            Some(text) => fsutil::write_atomic(&o.path, text)?,
            None => std::fs::remove_file(&o.path)?,
        }
        report.changed_files.push(o.path.display().to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests;

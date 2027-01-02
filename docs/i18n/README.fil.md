<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/images/brand/logo-b-lockup-dark-bg.png">
  <img alt="9Hub" src="../../docs/images/brand/logo-b-lockup-light-bg.png" width="360">
</picture>

**Ang AI router na talagang magagamit mo sa trabaho.**

**Gawa sa Rust 🦀.** Isang lokal na endpoint para sa Claude Code, Codex, Cline, OpenCode at iba pa.

Iisang native binary na ~15 MB, memory-safe, mga 26 MB ng RAM kapag idle. Hindi kailangan ng Node o Docker.<br>
Matalinong fallback, maraming account kada provider, routing na naipapaliwanag, at mas kaunting token na nasasayang sa maingay na tool output.

[![CI](https://github.com/9eco/9hub/actions/workflows/ci.yml/badge.svg)](https://github.com/9eco/9hub/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/9eco/9hub?include_prereleases&sort=semver)](https://github.com/9eco/9hub/releases)
[![Downloads](https://img.shields.io/github/downloads/9eco/9hub/total)](https://github.com/9eco/9hub/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-dea584?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Platforms](https://img.shields.io/badge/platform-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-lightgrey)](https://github.com/9eco/9hub/releases)
[![GitHub stars](https://img.shields.io/github/stars/9eco/9hub?style=social)](https://github.com/9eco/9hub/stargazers)

[Mabilis na simula](#quick-start) · [Mga feature](#features) · [Team / VPS](#run-it-for-your-team-vps--docker) · [Mga suportadong tool](#supported-tools) · [Mga provider](#providers) · [FAQ](#faq) · [Changelog](../../CHANGELOG.md)

[🇬🇧 English](../../README.md) · [🇨🇳 简体中文](README.zh-CN.md) · [🇯🇵 日本語](README.ja.md) · [🇰🇷 한국어](README.ko.md) · [🇪🇸 Español](README.es.md) · [🇧🇷 Português (Brasil)](README.pt-BR.md) · [🇷🇺 Русский](README.ru.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇷 Français](README.fr.md) · [🇻🇳 Tiếng Việt](README.vi.md) · [🇮🇩 Bahasa Indonesia](README.id.md) · [🇹🇭 ภาษาไทย](README.th.md) · 🇵🇭 **Filipino**

![Web app ng 9Hub: overview](../../docs/images/overview.png)

</div>

> [!NOTE]
> Maaaring mahuli ang saling ito sa README na Ingles, na siyang pangunahing sanggunian. Malugod naming tinatanggap ang mga pagwawasto sa pamamagitan ng pull request.

> **9AIHub** ang tawag sa 9Hub hanggang v0.3. Mananatili ang iyong mga setting, key at history: tingnan ang [pag-upgrade](../../docs/getting-started.md#upgrading-from-9aihub).
>
> **Malapit na:** `npx 9hub` at Homebrew. Habang hindi pa live ang mga ito, gamitin ang mga install script sa ibaba.
>
> **Status: v0.4.** Gumagana na nang buo ang router, CLI, web app, desktop app at server mode gamit ang mga API key mula sa
> 117 provider (bukod pa sa mga lokal na server) at 13 coding tool. Maagang bersyon pa ito: asahan ang ilang magaspang na bahagi
> at posibleng pagbabago sa config bago ang 1.0.
> Ipadala ang mga bug at ideya sa [Issues](https://github.com/9eco/9hub/issues).

**Bago sa v0.4.1:** [update sa presyo at model ng Gemini](../../CHANGELOG.md). **Bago sa v0.4.0:** [ang web app sa isang command](#1-install) · mas mahusay na fallback kapag na-retire o puno ang isang model ·
[model radar](../../docs/model-radar.md). **Bago sa v0.3.0:** [118 provider at `hub/free`](#code-for-free) ·
[mga account, hub key at sarili mong domain](#remote-access-accounts-and-hub-keys) ·
[hub ng team sa VPS (Docker + HTTPS)](#run-it-for-your-team-vps--docker) ·
[Runaway Guard](#runaway-guard-stop-agents-that-loop) · [Secret Shield](#secret-shield-keys-never-leave-your-machine) ·
[Prove](#prove-the-cheapest-model-that-can-do-your-work) · [pagsubaybay sa quota](#quota-tracking) ·
[mga combo model](#combo-models) · [routing na nagpapanatiling gumagana ang mga agent](#routing-that-keeps-agents-working) ·
[CLI Bridge](#cli-bridge-experimental-opt-in) · [Homebrew](#1-install).
Tingnan ang [changelog](../../CHANGELOG.md).

---

<a id="why-9hub"></a>

## Bakit 9Hub

Gumagamit ka ng Claude Code sa isang terminal, OpenCode sa isa pa, at Cline sa editor mo. Bawat isa ay humihingi ng
sariling key, sariling base URL, at sariling config file. Kapag tinamaan ng rate limit ang isang key, natitigil ang agent mo.
At kapag gusto mong malaman kung magkano ang lahat ng ito, limang dashboard ang bubuksan mo.

| Ang problema | Ang ginagawa ng 9Hub |
|---|---|
| Hiwalay ang setup ng bawat tool | Isinusulat ng `9hub connect claude-code` ang config para sa iyo, may kasamang backup. Ibinabalik ito ng `9hub disconnect`. |
| Isang 429 lang, tigil na ang agent | Nagfa-fallback ang mga **profile** sa iba't ibang tier at provider bago pa umabot ang unang byte sa tool mo. |
| "Bakit *iyon* ang ginamit na model?" | Nakatala sa bawat request **kung bakit** doon ito ni-route: aling mga kandidato ang nilaktawan at ang dahilan. |
| Maraming key para sa iisang provider | **Multi-account** na round-robin na may cooldown kada key. Nagpapahinga ang key na na-rate limit; tuloy ang iba. |
| Nagpe-paste ang mga agent ng malalaking `git diff`, test log at build log sa context | Pinapaliit ng **Squeeze** ang maingay na tool output bago ito ipadala. Hindi nito kailanman ginagalaw ang mga file read. |
| Hindi mo alam kung magkano ang nagagastos mo | Sinusubaybayan ng **savings ledger** ang token, gastos, at natipid ng Squeeze, kada request at kada araw. |
| Gastos na hindi mapigilan | **Arawang budget** kada tier. Kapag naabot ng isang tier ang limit, lilipat ang routing sa susunod. |

Hindi bilis ng proxy ang ipinagmamalaki rito. Galing sa model ang latency mo, hindi sa router. Ang mahalaga
ay setup sa isang command, routing na kaya mong ipaliwanag, at gastos na nakikita mo.

<a id="how-it-works"></a>

## Paano ito gumagana

```
  Claude Code ─┐                    ┌───────────────── 9hub (127.0.0.1:31391) ─────────────────┐
  OpenCode    ─┤  OpenAI Chat or    │                                                             │
  Cline       ─┼─ Anthropic ───────▶│  decode ─▶ Squeeze ─▶ Router ─▶ translate ─▶ upstream call   │
  Qwen Code   ─┤  Messages          │   (IR)    (tool output)  │       (wire format)              │
  Codex CLI   ─┘  or Responses      │                          │                                  │
                                    │        ledger: tokens · cost · savings · route reason      │
                                    └──────────────────────────┼──────────────────────────────────┘
                                                               │  profile hub/balanced
                         ┌─────────────────────────────────────┼──────────────────────────┐
                         ▼                                     ▼                          ▼
                 tier "primary"                         tier "cheap"                tier "local"
        Anthropic · OpenAI · Gemini · OpenRouter   DeepSeek · Haiku · Luna · …     Ollama
```

1. Nagpapadala ang tool mo ng karaniwang request na OpenAI Chat Completions, OpenAI Responses o Anthropic Messages.
2. Dine-decode ito ng 9Hub sa iisang internal na format, ipinapasa sa Squeeze ang mga resulta ng tool, at pumipili ng nakaayos na listahan
   ng mga kandidato mula sa profile mo.
3. Isinasalin nito ang request sa wire format ng provider (OpenAI, Anthropic o Gemini), ini-stream pabalik ang
   sagot sa format ng *tool mo*, at itinatala ang metadata sa lokal na SQLite ledger.

<a id="quick-start"></a>

## Mabilis na simula

<a id="1-install"></a>

### 1. I-install

```bash
npx 9hub               # try it: starts the hub and opens the web app
npm install -g 9hub    # keep it: from then on, just type 9hub
```

Walang Node.js? Gamitin ang installer:

```bash
# macOS and Linux
curl -fsSL https://raw.githubusercontent.com/9eco/9hub/main/install.sh | sh
```

```bat
:: Windows (Command Prompt or PowerShell)
powershell -ExecutionPolicy Bypass -c "irm https://raw.githubusercontent.com/9eco/9hub/main/install.ps1 | iex"
```

Bubukas ang web app sa browser mo sa `http://127.0.0.1:31391/`, naka-sign in na. Tumatakbo ang lahat sa
sarili mong computer. Sinusuri ng installer ang mga SHA-256 sum at hindi nito kailangan ng administrator rights.

Iba pang paraan ng pag-install:

- **Mga prebuilt binary** para sa Linux (x86_64, aarch64), macOS (Intel, Apple Silicon) at Windows (x86_64)
  ang nakalakip sa bawat [GitHub Release](https://github.com/9eco/9hub/releases), kasama ang mga SHA-256 sum.
- **Mula sa source** (Rust 1.85+; router at CLI lang, walang web app):
  `cargo install --locked --git https://github.com/9eco/9hub ninehub`. Sa Debian/Ubuntu, patakbuhin muna ang
  `sudo apt-get install pkg-config libdbus-1-dev`.
- Nasa parehong release page ang mga installer ng **desktop app** (`.dmg`, `.msi`/`.exe`, `.AppImage`/`.deb`).
  Hindi pa naka-sign ang mga ito sa ngayon.
- **Homebrew** (macOS at Linux, CLI na may kasamang dashboard):
  `brew install 9eco/tap/9hub`, saka `9hub`, o `brew services start ninehub` para magsimula rin ito sa pag-login.
  Kung sabihin ng brew na walang ganoong tap, hindi pa ito nai-publish: gamitin muna ang mga prebuilt
  binary. Wala pang cask ang desktop app dahil hindi pa ito naka-sign o notarized, at
  hindi tumatanggap ang Homebrew ng mga cask na bumabagsak sa macOS Gatekeeper
  ([detalye](../../docs/getting-started.md#homebrew)).
- **Docker** (server mode, para sa hub ng team): `docker pull ghcr.io/9eco/9hub:0.4.1`, o ang
  compose file na may awtomatikong HTTPS sa [Patakbuhin para sa team mo](#run-it-for-your-team-vps--docker).

<a id="opening-the-unsigned-desktop-app"></a>

#### Pagbubukas ng hindi naka-sign na desktop app

Hindi pa naka-code-sign ang mga desktop build, kaya magbababala ang OS mo sa unang pagbukas.
Suriin muna ang SHA-256 sum mula sa release page kung gusto mong makatiyak na sa amin galing ang file.

- **macOS:** buksan ang `.dmg` at i-drag ang 9Hub sa Applications, saka buksan ito nang isang beses. Haharangin ito ng macOS.
  Pumunta sa **System Settings → Privacy & Security**, mag-scroll pababa at i-click ang **Open Anyway**, saka kumpirmahin.
  (Sa macOS 15 Sequoia at mas bago, hindi na gumagana ang right-click → Open para sa mga app na hindi naka-sign.)
  Kung sabihin ng macOS na ang app "is damaged", patakbuhin nang isang beses ang `xattr -dr com.apple.quarantine /Applications/9Hub.app`.
- **Windows:** ipapakita ng SmartScreen ang "Windows protected your PC". I-click ang **More info**, saka ang **Run anyway**.
- **Linux:** i-`chmod +x 9Hub_*.AppImage` at patakbuhin ito, o i-install ang `.deb`.

Ayaw mong magpatakbo ng app na hindi naka-sign? Gamitin ang web app: pareho ang mga screen nito.

<a id="2-run-it-add-a-key-connect-your-tool"></a>

### 2. Patakbuhin, magdagdag ng key, ikonekta ang tool mo

```bash
9hub                                          # start the hub and open the web app
echo "$ANTHROPIC_API_KEY" | 9hub add-key anthropic   # key is read from stdin, stored in your OS keychain
9hub connect claude-code                      # point Claude Code at 9Hub (backup + reversible)
```

I-restart ang `claude`, patakbuhin ang `/status`, at dapat mong makita ang base URL ng 9Hub. Iyon lang.
Magdagdag ng iba pang key (`openai`, `gemini`, `openrouter`, `deepseek`) at magsisimula ang default na profile na `hub/balanced`
na gamitin ang mga ito bilang fallback.

Puwede ka ring magdagdag ng key at magkonekta ng tool sa web app (**Providers** at **Connect tools**).
Tuloy-tuloy ang hub sa background hanggang `9hub stop` o hanggang i-restart mo ang computer.

Kumpletong gabay: [docs/getting-started.md](../../docs/getting-started.md).

<a id="cli-at-a-glance"></a>

### Buod ng CLI

| Command | Ang ginagawa nito |
|---|---|
| `9hub` / `9hub open [--no-browser]` | Binubuksan ang web app nang naka-sign in; sinisimulan ang hub sa background kung kailangan |
| `9hub stop` | Pinapahinto ang hub |
| `9hub serve [--host H] [--port P]` | Pinapatakbo ang router sa terminal na ito (mga service, container, debugging) |
| `9hub connect <client>` | Kino-configure ang client para gumamit ng 9Hub (mga auto client), o ipini-print ang eksaktong manwal na hakbang |
| `9hub disconnect <client>` | Tinatanggal lang ang isinulat ng 9Hub at ibinabalik ang mga napatungang value |
| `9hub clients` | Inililista ang mga suportadong client: nakita, nakakonekta, auto o manwal |
| `9hub status` | Ipinapakita kung tumatakbo ang router, ang address nito, at ang mga numero ngayong araw |
| `9hub key [--show]` | Ipini-print ang lokal mong `sk-hub-…` client key (nakatago maliban kung may `--show`) |
| `9hub key create\|list\|revoke` | Mga key na inisyu ng hub (`sk-hub-u-…`) na may limit sa token, gastos, rate at model |
| `9hub user add\|list\|disable\|enable\|delete\|reset-password` | Mga account para sa web dashboard (owner + mga basic account) |
| `9hub public setup\|status\|stop` | Pampublikong access sa sarili mong domain sa pamamagitan ng Cloudflare Tunnel (naka-off bilang default) |
| `9hub add-key <provider> [--label L] [--base-url URL]` | Nagdaragdag ng provider account; binabasa ang key mula sa stdin (o itinatanong) |
| `9hub providers` | Inililista ang mga provider at ang mga account na na-configure mo |
| `9hub prove scan\|tasks\|run\|report` | Prove: inuulit ang sarili mong mga commit sa iba't ibang model, at mga test mo ang nagmamarka (libre ang `scan` at `run --dry-run`) |
| `9hub doctor [--network]` | Sinusuri ang config, port, database, mga secret at client setup; nagpapadala rin ang `--network` ng maliit na test request kada account |

<a id="features"></a>

## Mga feature

<a id="profiles-pick-a-strategy-not-a-model"></a>

### Mga profile: pumili ng diskarte, hindi ng model

Ipadala ang model name na `hub/<profile>` at dadaanan ng 9Hub ang mga tier ng profile ayon sa pagkakasunod. Sa loob ng isang tier,
sunod-sunod na sinusubukan ang mga target, at iniikot nang round-robin ang mga account ng bawat provider. Magpadala ng tiyak na pangalan
(`anthropic/claude-sonnet-5-6`, o `claude-sonnet-5-6` lang) para lampasan ang mga profile.

**`hub/best`**: pinakamalalakas na model muna; nagfa-fallback lang kapag pumalya.

| Tier | Mga target |
|---|---|
| frontier | Claude Fable 5.2, GPT-6.3 Astra, Gemini 4 Carbon (direkta, saka sa OpenRouter) |
| strong | Claude Opus 5.6, Claude Opus 5.5, Gemini 4 Neon (direkta, saka sa OpenRouter) |

**`hub/balanced`** (default): malalakas na mid-size na model, saka mga murang provider, saka lokal.

| Tier | Mga target |
|---|---|
| primary | Claude Sonnet 5.6, Claude Sonnet 5.5, GPT-6.2 Sol, Gemini Helium (direkta, saka sa OpenRouter) |
| cheap | DeepSeek V4 Pro, DeepSeek V4.1 Flash (direkta, saka OpenRouter), Gemini 3.8 Flash, Claude Haiku 5.5, GPT-6 Luna, … |
| local | Ollama `qwen3-coder`, `qwen3.5` |

**`hub/cheap`**: pinakamurang model na may sapat na kakayahan muna, saka lokal.

| Tier | Mga target |
|---|---|
| cheap | DeepSeek V4.1 Flash, Claude Haiku 5.5, GPT-6 Luna, Gemini 3.5 Flash-Lite, DeepSeek V4 Pro (direkta at sa OpenRouter) |
| local | Ollama `qwen3-coder`, `qwen3.5` |

**`hub/free`**: mga opisyal na free tier lang, pinakamalalakas na libreng coding model muna, saka lokal. Itinatala sa $0.

| Tier | Mga target |
|---|---|
| free | NVIDIA Kimi K3, NVIDIA DeepSeek V4 Pro, OpenRouter GLM-5.3 `:free`, NVIDIA GLM-5.3, Gemini 3.8 Flash, Cerebras / Groq Qwen 3.8 27B, Cohere Command A+, GPT-OSS 120B (Cerebras, Groq, SambaNova), Requesty Gemma 4 31B, Gemini 3.5 Flash-Lite |
| local | Ollama `qwen3-coder`, `qwen3.5` |

<a id="code-for-free"></a>

### Mag-code nang libre

Nagra-route lang ang `hub/free` sa mga model na nakalista sa opisyal na free tier ng isang provider, kaya makapagpapatakbo ka ng coding
agent kahit walang credit card. Kumuha ng isa o higit pa sa mga key na ito (lahat libre, walang sangkot na subscription token):

| Key | Saan | Ang makukuha mo |
|---|---|---|
| NVIDIA API Catalog | [build.nvidia.com](https://build.nvidia.com) | Kimi K3, DeepSeek V4 Pro, GLM-5.3 sa trial na walang bayad kada token (~40 RPM) |
| Google AI Studio | [aistudio.google.com](https://aistudio.google.com) | Gemini 3.8 Flash at 3.5 Flash-Lite gamit ang key na walang billing (maliit ang arawang limit) |
| Cerebras | [cloud.cerebras.ai](https://cloud.cerebras.ai) | Qwen 3.8 27B at GPT-OSS 120B, mga 1M token/araw |
| Groq | [console.groq.com](https://console.groq.com) | GPT-OSS at Qwen 3.8 27B, 100 request/araw kada model |
| OpenRouter | [openrouter.ai](https://openrouter.ai) | Mga `:free` na model gaya ng GLM-5.3, 50 request/araw (1,000 matapos mag-top-up ng $10) |
| Cohere | [dashboard.cohere.com](https://dashboard.cohere.com) | Command A+, libre hanggang sa mga rate limit |
| SambaNova, Requesty | [cloud.sambanova.ai](https://cloud.sambanova.ai), [app.requesty.ai](https://app.requesty.ai) | GPT-OSS 120B / Gemma 4 31B, maliit ang arawang limit |

```bash
9hub add-key nvidia        # paste the key when prompted; repeat for each provider
9hub add-key gemini
9hub connect claude-code --map opus=hub/free --map sonnet=hub/free --map haiku=hub/free
```

Inililista ng filter na **Providers → Free tier** sa desktop app ang bawat free tier kasama ang mga limit nito at
link sa pag-sign up. Itinatala sa $0 ang mga request na dumaan sa `hub/free` para sa mga free-tier na model; ang
parehong model na naabot sa ibang paraan (halimbawa, direktang `gemini/gemini-3.8-flash`) ay mananatili sa bayad na presyo,
dahil sinisingil ng Gemini, Groq at Cerebras ang parehong model id sa mga bayad na key. Madalas magbago ang mga free tier at
may rate limit ang mga ito: magdagdag ng ilang provider para may mapag-fallback-an ang `hub/free`, at panatilihing huling tier ang mga
lokal na model.

Simpleng config lang ang mga profile: i-edit, magdagdag ng sarili mo, at magtakda ng arawang budget kada tier.
Detalye: [docs/profiles-and-routing.md](../../docs/profiles-and-routing.md).

<a id="explainable-routing"></a>

### Routing na naipapaliwanag

May dalang route reason ang bawat request sa log, halimbawa:

```
model_map 'claude-*' → hub/balanced; balanced/cheap #2: deepseek/deepseek-flash via 'personal'
(skipped: anthropic key 'work' cooling down 42s for claude-sonnet-5-5, openai/gpt-6.2-sol: no enabled openai account, …)
```

Inuuri muna ang mga error bago magpasya kung ano ang gagawin. Kapag pumalya ang auth o naubos ang quota, **key na iyon** ang nagku-cooldown;
kapag rate limit, umaatras ang **key at model na iyon**; maikli ang cooldown para sa 5xx at timeout; ang maling request ay
ibinabalik sa iyo nang walang binabago at hindi kailanman nagpapa-cooldown sa maayos na key. Nangyayari lang ang fallback bago ma-stream ang unang
token, kaya hindi ka makakakuha ng kalahating sagot mula sa isang model at kalahati mula sa iba.

<a id="routing-that-keeps-agents-working"></a>

### Routing na nagpapanatiling gumagana ang mga agent

- **Session stickiness.** Napupunta ang mga kasunod na turn ng isang usapan sa parehong key at model ng
  nakaraang turn habang maayos pa ito, kaya patuloy na tumatama ang prompt cache ng Anthropic, OpenAI, DeepSeek at Gemini.
  Ginagamit ang session id ng Claude Code, session id ng Codex at `prompt_cache_key` kapag ipinadala;
  kung wala, hash ng simula ng usapan. Mga hash lang, nasa memory, sa loob ng isang oras.
- **Pagbawi ng tool call.** Kapag isinulat ng mura o open na model ang tool call bilang text (`<tool_call>…`,
  `[TOOL_CALLS]…`, isang JSON block), ginagawa itong tunay na tool call ng hub para sa client mo, pero kung
  tumutukoy lang ito sa idineklarang tool at tugma sa schema ang mga argument. Kung hindi, hinahayaan ang text.
- **Failover sa walang-lamang sagot.** Ang sagot na 200 na walang text at walang tool call ay sinusubukan muli sa susunod na
  kandidato bago pa may umabot sa tool mo, kasama ang mga stream.

Detalye: [docs/profiles-and-routing.md](../../docs/profiles-and-routing.md#session-stickiness).

<a id="runaway-guard-stop-agents-that-loop"></a>

### Runaway Guard: pigilan ang mga agent na paikot-ikot

Minsan naiipit ang mga agent: parehong tool call, parehong argument at parehong resulta, nang paulit-ulit,
o isang session na sumusunog ng token nang higit na higit sa karaniwang gawain. Binabantayan ng hub ang bawat agent session
(mga hash lang, nasa memory) para sa mga paulit-ulit na magkakaparehong turn (6 bilang default), mahigit 120 request kada
minuto, o mahigit 50 M token / $20 sa isang session. Sa unang pagkakataon, **nagbababala** ito (route note,
`x-9hub-guard: warn`, dashboard); kapag nagpatuloy ang loop, **hinaharang** nito ang session nang 10 minuto
na may malinaw na error sa sariling format ng tool mo: *"9Hub Runaway Guard stopped this session: … Resume
in the dashboard or wait 10 min."* Hindi kailanman umaabot sa provider ang mga hinarang na request. Ipagpatuloy mula sa
Guard panel ng dashboard o gamit ang `9hub guard resume <id>`; puwedeng may sariling session
cap ang mga hub key. Detalye: [docs/runaway-guard.md](../../docs/runaway-guard.md).

<a id="secret-shield-keys-never-leave-your-machine"></a>

### Secret Shield: hindi umaalis sa machine mo ang mga key

Bago ipadala ang request sa provider, tinatakpan ng hub ang mga API key at token na makikita nito sa mga prompt at resulta ng
tool (OpenAI, Anthropic, Google, AWS, GitHub, Slack, Stripe, mga JWT, private key, mga high-entropy na
secret sa `.env`, mga key ng 9Hub, at bawat provider key na nakaimbak sa hub sa pamamagitan ng eksaktong pagtutugma) gamit ang mga hindi nagbabagong
placeholder gaya ng `[REDACTED:openai_key:3f2a]`. Kapag isinulat pabalik ng model ang isang placeholder (halimbawa,
isang agent na nagsusulat ng `.env` mo), ibinabalik ng hub ang tunay na value papunta sa tool mo, kasama ang mga
stream. Nabubuhay lang ang mapping para sa request na iyon. Sinasabi ng route reason na `shield: masked 2 secrets`; mga uri
lang ang binibilang ng dashboard, hindi kailanman ang mga value. `[shield] mode = "off" | "mask" | "mask_restore"`, mga allowlist
pattern, at sa isang server ay puwede itong gawing sapilitan para sa mga hub key.
Detalye: [docs/secret-shield.md](../../docs/secret-shield.md).

<a id="prove-the-cheapest-model-that-can-do-your-work"></a>

### Prove: ang pinakamurang model na kayang gawin ang trabaho *mo*

Kaunti lang ang sinasabi ng mga benchmark tungkol sa codebase mo. Dinadaanan ng `9hub prove scan` ang git history mo at pumipili ng
mga commit na sabay na nagbabago ng code at test, saka sinusuri ang bawat isa sa pansamantalang kopya: dapat bumagsak ang mga test ng
commit sa parent at pumasa sa commit mismo (dalawang beses, para maalis ang mga pabago-bagong test). Wala itong gastos
at hindi nito ipinapadala kahit saan ang code mo. Ipinapakita ng `9hub prove run --models a/x,b/y --dry-run` ang plano at tantiya ng gastos
batay sa mga presyo sa catalog. Sa tunay na run, inuulit ang mga gawain sa bawat model sa pamamagitan ng hub gamit ang parehong
built-in na harness (tumatakbo ang mga command ng model sa Docker o bubblewrap sandbox na walang network),
minamarkahan ang bawat pagsubok gamit ang orihinal na mga test ng commit, at ipinapakita ng `9hub prove report` ang pass rate
na may 95% interval, gastos kada nalutas na gawain at median na oras kada model.

**Gumagastos ng pera ang mga tunay na run at ipinapadala ang code mo sa mga model na inilista mo, kaya naka-off ang mga ito bilang default.**
Kailangan ng mga ito ang `[prove] allow_paid = true`, tahasang `--budget-usd` (ipinapatupad ng pansamantalang hub key
na binabawi pagkatapos) at `--yes`. Detalye: [docs/prove.md](../../docs/prove.md).

<a id="squeeze-smaller-tool-output-same-signal"></a>

### Squeeze: mas maliit na tool output, parehong impormasyon

Nagpe-paste ang mga coding agent ng hilaw na command output sa context: 300 linya ng pumasang test, progress ng `npm install`,
mga recursive na listahan, at higanteng diff. Isinusulat muli ng Squeeze ang mga resultang iyon bago ipadala sa
provider: inaalis ang ANSI at mga inuulit na progress bar, itinatabi ang mga bumagsak na test at inaalis ang mga pumasa, binubuod
ang mga listahan, inaalis ang mga umuulit na linya ng build, at nililimitahan ang sobrang habang output sa simula + dulo.

Sa aming 10 naitalang fixture mula sa totoong gawain (cargo/pytest/go test, cargo build, npm install, git
diff/status/log, `ls -R`, `rg`), binabawasan ng Squeeze ang text ng resulta ng tool nang **82.6%** sa kabuuan (mula 64%
hanggang 99.6% kada fixture; `git diff` 32%). Sadyang maingay ang mga fixture na iyon. Ang totoong session ay may
dala ring system prompt, code, at file read na hindi kailanman ginagalaw ng Squeeze, kaya **asahan ang mas mababa kada
session: ang target ng disenyo ay humigit-kumulang 20 hanggang 40% na mas kaunting input token sa mga agent session na madalas gumamit ng tool.**
Hindi pa kami nakakapag-benchmark ng buong session; ituring ang saklaw na iyon bilang layunin, hindi sukat.

**Hindi kailanman** binabago ng Squeeze ang mga tool na nagbabasa ng file (`Read`, `read_file`, `view`, …) o mga command na gaya ng `cat`/`head`/`sed`,
dahil kailangang eksaktong tumugma sa mga byte na iyon ang susunod na Edit call ng agent mo. Dumadaan nang walang galaw ang maiikling error
(wala pang 4,000 character). Hindi kailanman pinapahaba ang output.
Detalye: [docs/squeeze.md](../../docs/squeeze.md).

<a id="savings-ledger"></a>

### Savings ledger

Itinatala ng bawat request ang mga token na pumasok/lumabas, cache read/write, gastos (mula sa presyo sa TOML ng provider),
mga token na natipid ng Squeeze at ang halaga nito sa dolyar. Ipinapakita ng desktop app ang kabuuan para sa
ngayong araw, 7 araw at 30 araw.

<a id="multi-account-round-robin"></a>

### Multi-account na round-robin

Magdagdag ng ilang key para sa iisang provider (`--label work`, `--label personal`). Pinagpapalit-palit ng router ang mga ito
at sinusubaybayan ang kalagayan ng bawat key: cooldown, huling error, latency, at bilang ng tagumpay at pagpalya.

<a id="quota-tracking"></a>

### Pagsubaybay sa quota

Ipinapakita ng **Quota** page kung gaano na karami ang nagamit sa bawat provider key at hub key at kung kailan ito
magre-reset, na may babala sa 80%. Galing ang mga numero sa mga rate-limit header na ipinapadala na ng mga provider
(OpenAI, Anthropic, Groq at iba pang API na estilong OpenAI, at OpenRouter kapag `429`), sa mga key-info endpoint ng OpenRouter
at DeepSeek kung io-on mo iyon, o sa mga limit na ikaw mismo ang naglagay (arawan o
buwanang request, token o dolyar, na may oras, araw at timezone ng reset), na binibilang ng hub.
Nilalaktawan ang naubos na key hanggang mag-reset ito. Hindi kailanman gumagastos ng request ang hub para lang tingnan ang quota at
hindi nito binabasa ang mga subscription token. Detalye: [docs/quota.md](../../docs/quota.md).

<a id="combo-models"></a>

### Mga combo model

Pangalanan ang sarili mong model, gaya ng `my-coder`, at bigyan ito ng nakaayos na listahan ng mga `provider/model` na target
na may diskarteng fallback, weighted round-robin o pinakamura muna. Matatawag ito ng anumang client sa `/v1`,
nakalista ito sa `/v1/models`, at sakop din ng model allowlist ng hub key ang mga target nito.

```sh
9hub combo add my-coder anthropic/claude-sonnet-5-5 openai/gpt-6.2-sol
```

Pamahalaan ang mga combo sa **Combos** page (i-drag para ayusin ang pagkakasunod, subukan kung aling target ang sasagot) o gamit ang
`9hub combo add|list|rm|test`. Detalye: [docs/combos.md](../../docs/combos.md).

<a id="decision-router-experimental-off-by-default"></a>

### Decision router (eksperimental, naka-off bilang default)

Ang combo na may diskarteng `decision` ay nagtatanong muna sa isang maliit na decision model kung madali o
mahirap ang gawain, isang beses kada session: napupunta ang madadali sa mga murang target ng combo, at ang mahihirap sa malalakas.
Kapag may timeout, error o mababang kumpiyansa, inuuna ang malalakas na target. Gumamit ng lokal na tagapasya
([Ollaya](https://github.com/ollaya-dev/ollaya), o anumang chat model sa Ollama) o ng hosted na
[TypeSafe Jev](https://docs.typesafe.ai/models) nang direkta o sa OpenRouter. Isang maikling sipi lang
ng pinakahuling mensahe ng user ang ipinapadala, natakpan na ng Secret Shield, at hindi kailanman kapag nagpadala ang client ng
`x-9hub-shield: off`. May sariling hanay sa ledger ang bawat decision call, kaya nakikita ang gastos nito.

```sh
9hub combo add auto anthropic/claude-sonnet-5-5@hard deepseek/deepseek-flash@easy --strategy decision
```

I-on ito sa **Settings → Decision router**. Detalye: [docs/decision-router.md](../../docs/decision-router.md).

<a id="free-model--price-updates"></a>

### Libreng update sa model at presyo

Dumarating sa hub mo ang mga bagong model, pagbabago ng presyo, context window at free tier sa mismong araw na na-merge ang mga ito,
nang walang upgrade. Ibinebenta ito ng ibang router bilang subscription; dito, libre. Bawat pagbabago sa
[`providers/`](../../providers/) ay binubuo bilang naka-sign na catalog; sinusuri ito ng hub isang beses kada araw, bineberipika
ang Ed25519 signature, tinatanggihan ang mas luma o sobrang laking file, at itinatabi ang huling maayos na kopya kapag offline.
Data lang ang ina-update nito: hindi nito kailanman binabago ang endpoint o auth ng provider na ginagamit mo na, at laging
nananaig ang sarili mong mga provider file. Anonymous ang request (walang id, walang telemetry). I-off ito gamit ang
`[catalog] auto_update = false`, o tingnan ang bersyon at ang **Check now** sa **Settings → Model catalog**
at sa `9hub catalog status|update`. Tumatakbo lang ang pagsusuri sa mga build na may dalang
public key ng catalog; hangga't hindi pa ito inilalathala ng mga maintainer ([setup ng maintainer](../../docs/catalog.md#maintainer-setup-one-time)),
walang ginagawang request ang hub at ginagamit nito ang data na kasama sa binary. Detalye: [docs/catalog.md](../../docs/catalog.md).

Araw-araw na ikinukumpara ng [model radar](../../docs/model-radar.md) ang mga provider file sa models.dev at nagbubukas ito ng pull request na may mga bagong model at pagbabago ng presyo para suriin ng maintainer.

<a id="budgets"></a>

### Mga budget

Itakda ang `daily_budget_usd` sa anumang tier. Kapag naabot ng gastos ngayong araw sa tier na iyon ang limit,
nilalaktawan ang tier (at sinasabi ito ng route reason) hanggang sa susunod na araw.

<a id="web-app"></a>

### Web app

I-type ang `9hub` at bubukas ang web app sa browser mo: overview, live na daloy ng mga request na may route reason,
chat, mga provider at key, mga profile, usage, one-click na pagkonekta ng client, mga setting, at ⌘K command
palette. Kasama na ito sa `9hub` binary at inihahain lang sa computer mo maliban kung io-on mo ang
[pampublikong access](#remote-access-accounts-and-hub-keys).

![Mga live na request](../../docs/images/live.png)

<a id="desktop-app-optional"></a>

### Desktop app (opsyonal)

Parehong mga screen sa isang Tauri 2 tray app na tumatakbo ang router sa loob ng mismong proseso. Kapag isinara ang window,
patuloy na tumatakbo ang router sa tray.

Detalye: [docs/desktop.md](../../docs/desktop.md).

<a id="sharing-the-web-app-read-only"></a>

### Pagbabahagi ng web app na read-only

Nagpi-print ang `9hub share` ng
**view-only na link** para sa ibang device sa network mo: live na daloy, usage at kalagayan ng mga provider, pero walang
key, prompt o setting. Bawiin ito anumang oras gamit ang `9hub share --revoke`.
Detalye: [docs/remote-dashboard.md](../../docs/remote-dashboard.md).

<a id="remote-access-accounts-and-hub-keys"></a>

### Remote access, mga account at hub key

Gamitin ang hub mula saanman sa sarili mong domain (`https://hub.example.com`). Sa **Settings › Public
access**, mag-paste ng Cloudflare API token, pumili ng zone at subdomain, at ise-set up ng hub ang
Cloudflare Tunnel at ang DNS record nito. Pinapatakbo nito ang naka-install mong `cloudflared`; walang ibang isinasama.
Walang domain? Gumamit ng mabilisang `trycloudflare.com` tunnel. Naka-off ang pampublikong access bilang default, at
walang anonymous sa pampublikong host name:

- **Mga account.** Nakukuha ng owner ang buong dashboard pagkatapos mag-sign in (argon2id password at opsyonal na
  TOTP 2FA). Nakikita ng mga basic account na ginawa mo ang usage ng sarili nilang key at nakakapag-chat sila gamit ang mga iyon.
- **Mga hub key** (`sk-hub-u-…`). Bigyan ang bawat tao o tool ng sariling key, na may arawan at buwanang limit sa token,
  limit sa USD, request kada minuto, model glob at petsa ng pag-expire. Kapag lumampas sa limit, makakakuha ang request ng `429`
  o `403` sa sariling error format ng client, na tumutukoy sa limit at kung kailan ito magre-reset. Iniimbak ang mga key bilang
  hash, isang beses lang ipinapakita, at agad na nababawi. May usage bar ang Keys page para sa bawat limit.
- **Audit log** ng mga sign-in, bigong sign-in, at pagbabago sa key, user at configuration, kasama ang
  IP ng client.

Detalye: [docs/remote-access.md](../../docs/remote-access.md).

<a id="run-it-for-your-team-vps--docker"></a>

### Patakbuhin para sa team mo (VPS / Docker)

Isang hub para sa buong kumpanya: idinaragdag ng admin ang mga provider API key na binabayaran ng kumpanya, at
nakakakuha ang bawat empleyado ng account at sariling hub key na may limit sa token, USD, rate at model.
Itinuturing ng **server mode** na pampubliko ang bawat request: owner sign-in (+ 2FA) para sa dashboard, mga hub key
para sa `/v1`, walang admin token sa HTTP, at walang CLI Bridge (personal ang mga subscription). Naka-encrypt habang nakaimbak ang mga
provider key gamit ang susing itinatabi mo sa labas ng data volume. Nilalaktawan ng `hub/free` sa server ang mga trial key ng NVIDIA NIM at
Cohere, dahil sakop lang ng mga tuntunin ng trial ang sariling pagsubok ng may-ari ng key, hindi
ang hub na pinagsasaluhan ng kumpanya (puwede itong i-on muli ng admin).

```sh
git clone https://github.com/9eco/9hub.git && cd 9hub/deploy
cp .env.example .env                                  # HUB_DOMAIN=hub.example.com
mkdir -p secrets && openssl rand -hex 32 > secrets/9hub_secrets_key
sudo chown 10001:10001 secrets/9hub_secrets_key && sudo chmod 400 secrets/9hub_secrets_key
docker compose up -d                                  # 9Hub + Caddy (automatic HTTPS)
docker compose exec 9hub 9hub user add admin --owner
```

Hinihila ng compose file ang `ghcr.io/9eco/9hub` (linux/amd64 at linux/arm64; i-pin ang bersyon
gamit ang `NINEHUB_VERSION=0.4.1` sa `deploy/.env`). Ang release workflow ang nagpu-push ng image, kaya
lumalabas ito nang kaunti pagkatapos ng mga release file. Para i-build ito mula sa checkout na ito, i-uncomment ang
linyang `build:` sa `deploy/docker-compose.yml`.

Pagkatapos, mag-sign in sa `https://hub.example.com`. Kung walang Docker: `9hub serve --server --public-url https://hub.example.com`
sa likod ng anumang TLS reverse proxy, gamit ang systemd unit sa
[`deploy/9hub.service`](../../deploy/9hub.service). Mga backup, upgrade, pagpapalit ng key at firewall:
[docs/server-mode.md](../../docs/server-mode.md).

<a id="supported-tools"></a>

## Mga suportadong tool

| Client | Setup | Paano |
|---|---|---|
| **Claude Code** | Auto + model mapping | Itinatakda ang `ANTHROPIC_BASE_URL` at `ANTHROPIC_AUTH_TOKEN` sa `~/.claude/settings.json`. Opsyonal na imina-map ang mga tier na Opus / Sonnet / Haiku, mga subagent at ang panimulang model sa anumang 9Hub target (`9hub connect claude-code --map opus=hub/best --map haiku=hub/cheap`). |
| **OpenCode** | Auto + model mapping | Nagdaragdag ng `9hub` provider (`@ai-sdk/openai-compatible`), `model` at opsyonal na `small_model` sa `~/.config/opencode/opencode.json`. |
| **Qwen Code** | Auto + model mapping | Nagdaragdag ng `modelProviders.openai` entry, pinipili ang OpenAI auth type at itinatakda ang `model.name` sa `~/.qwen/settings.json`. |
| **Factory Droid** | Auto + model mapping | Nagdaragdag ng hanggang tatlong `9Hub · <model>` entry sa `customModels` sa `~/.factory/settings.json`. |
| **DeepSeek Harness** | Auto | Itinatakda ang `DEEPSEEK_BASE_URL` at `DEEPSEEK_API_KEY` sa `~/.dsh/.env` (`9hub connect dsh`). Anthropic Messages ang gamit ng DeepSeek route nito; i-map ang `deepseek-*` gamit ang `model_map`. |
| **Zed** | Auto + model mapping | Nagdaragdag ng `9Hub` provider at default na model sa `settings.json` ng Zed nang hindi ginagalaw ang mga comment. I-paste ang hub key nang isang beses sa Settings → AI → LLM Providers. |
| **Goose** | Auto + model mapping | Nagdaragdag ng `custom_9hub` provider at pinipili ito gamit ang `GOOSE_PROVIDER` at `GOOSE_MODEL` sa `~/.config/goose/config.yaml`. |
| **Aider** | Auto + model mapping | Itinatakda ang `openai-api-base`, `openai-api-key` at `model` (opsyonal ang `weak-model`) sa `~/.aider.conf.yml`. |
| **Cline**, **Roo Code**, **Kilo Code** | Manwal | OpenAI Compatible provider na may base URL na `http://127.0.0.1:31391/v1` at ang `sk-hub-…` key mo. Nasa storage ng editor ang mga setting ng mga extension na ito, kaya hindi namin maisusulat ang mga iyon. |
| **Continue** | Manwal | Isang `provider: openai` na model na may `apiBase` sa `~/.continue/config.yaml`. |
| **Crush** | Manwal | Custom completions provider sa `crushrc`. |
| **Codex CLI** | Auto + model mapping | Nagdaragdag ng `[model_providers.9hub]` provider na may `wire_api = "responses"` pati `model_provider` at `model` sa `~/.codex/config.toml`. Nakikipag-usap ang Codex sa OpenAI **Responses API** ng 9Hub (`/v1/responses`), na nagra-route sa anumang provider. |
| **Cursor** | Hindi suportado | Tinatawag ng Cursor ang mga custom endpoint mula sa sarili nitong mga server, kaya hindi nito maabot ang hub sa `127.0.0.1`. Hindi suportado at hindi inirerekomenda ang paglalantad ng 9Hub sa internet. |

Isang beses na bina-back up ng `connect` ang orihinal na file (`<file>.9hub.bak`), atomic ang pagsulat nito, hindi nito ginagalaw
ang file na hindi nito ma-parse, at itinatala nito ang eksaktong binago para iyon lang ang ibalik ng `disconnect`.
Detalye at sanggunian kada client: [docs/clients.md](../../docs/clients.md).

Gagana rin ang anumang ibang tool na gumagamit ng OpenAI Chat Completions, OpenAI Responses API (stateless) o Anthropic
Messages: ituro ito sa
`http://127.0.0.1:31391/v1` (OpenAI) o `http://127.0.0.1:31391` (Anthropic) gamit ang `sk-hub-…` key mo.

<a id="providers"></a>
<a id="supported-providers"></a>

## Mga suportadong provider

Binuo mula sa [`providers/*.toml`](../../providers/): 117 API at lokal na provider, lahat nasa v0.3.0
(nasa [CLI Bridge](#cli-bridge-experimental-opt-in) ang paliwanag sa tatlong opt-in na CLI Bridge entry).
Bineripika ang mga presyo at listahan ng model noong 2026-12-21 at 2026-12-22.
Nasa [README na Ingles](../../README.md#providers) ang buong talahanayan na may id, tier, bilang ng model, free tier at mga tala.

- **Mga model lab (16):** OpenAI, Anthropic, Google Gemini, xAI, Mistral, Cohere, DeepSeek, Meta, Amazon Nova, AI21, Arcee, Reflection AI, Sakana AI, poolside, WRITER, Upstage
- **Mabilis na inference at GPU cloud (27):** Groq, Cerebras, Fireworks, Together, Hyperbolic, Nebius, Chutes, SambaNova, DeepInfra, Novita, Baseten, Parasail, FriendliAI, Crusoe, GMI Cloud, Featherless, Morph, Doubleword, Tenstorrent, W&B (CoreWeave), Prime Intellect, NEAR AI, Phala, Tinfoil, Synthetic, Tinker, Ollama Cloud
- **Mga gateway at aggregator (13):** OpenRouter, NVIDIA NIM, Vercel AI Gateway, Requesty, Hugging Face, AI/ML API, Kilo, LLM Gateway, OpenCode Console, Abacus.AI, Poe, Venice, Cortecs
- **Mga hyperscaler at platform (8):** Amazon Bedrock, Azure OpenAI, Cloudflare Workers AI, Oracle OCI, Snowflake Cortex, DigitalOcean, Vultr, Hetzner
- **Europa (8):** Scaleway, OVHcloud, STACKIT, Infomaniak, evroc, Berget, Regolo, CloudFerro
- **Tsina at Asya (22):** Qwen (Model Studio, Bailian), Z.ai / Zhipu, Moonshot Kimi (+ China), MiniMax (+ China), SiliconFlow (+ China), StepFun, Baidu Qianfan, Volcano Engine Ark, BytePlus, Tencent TokenHub, Huawei MaaS, SenseNova, Xiaomi MiMo, LongCat, Qiniu, ModelScope, Sarvam
- **Mga lokal na server, walang key (23):** Ollama, LM Studio, vLLM, llama.cpp, Jan, SGLang, LocalAI, TGI, Docker Model Runner, Xinference, LiteLLM Proxy, KoboldCpp, TabbyAPI, GPT4All, text-generation-webui, Lemonade, mistral.rs, exo, LMDeploy, llamafile, RamaLama, llama-swap, MLX LM

Isang TOML file at isang linya ng Rust sa built-in na listahan lang ang kailangan para magdagdag ng provider na gumagamit ng umiiral nang wire format.
Tingnan ang [docs/adding-a-provider.md](../../docs/adding-a-provider.md).

<a id="configuration"></a>

## Configuration

Ginagawa ang `config.toml` sa unang pagpapatakbo, may bagong lokal na key at ang mga built-in na profile.

| OS | Config (`config.toml`, `providers/`) | Data (`9hub.db`) |
|---|---|---|
| Linux | `~/.config/9hub/` | `~/.local/share/9hub/` |
| macOS | `~/Library/Application Support/9hub/` | pareho |
| Windows | `%APPDATA%\9hub\` | pareho |

| Variable | Epekto |
|---|---|
| `NINEHUB_HOME` | Inilalagay ang lahat (config, mga provider, database, secrets file) sa iisang directory na ito |
| `NINEHUB_SECRETS=file` | Iniimbak ang mga API key sa `secrets.json` na `0600` sa halip na sa keychain ng OS (mga headless server, CI) |
| `NINEHUB_CATALOG_AUTO_UPDATE=0` | Ino-off ang arawang pagsusuri ng naka-sign na catalog (nananaig sa `[catalog] auto_update`) |

```toml
host = "127.0.0.1"
port = 31391
api_key = "sk-hub-…"          # generated proxy key; clients send it as Bearer / x-api-key on /v1
admin_token = "sk-hub-admin-…" # generated; desktop app and CLI only, for /api (never put it in a tool)
retention_days = 30

[router]
default_profile = "balanced"

# Rewrite client model names before routing. Longest matching glob wins.
[router.model_map]
"claude-*" = "hub/balanced"
"gpt-*"    = "hub/cheap"

[[router.profiles]]
id = "work"
description = "Sonnet first, DeepSeek as a capped fallback"

  [[router.profiles.tiers]]
  name = "primary"
  targets = ["anthropic/claude-sonnet-5-5", "openrouter/anthropic/claude-sonnet-5.5"]

  [[router.profiles.tiers]]
  name = "cheap"
  targets = ["deepseek/deepseek-flash"]
  daily_budget_usd = 2.0

[squeeze]
enabled = true
min_chars = 400
max_chars = 24000
exempt_tools = []
```

Pinapalitan ng listahang `profiles` ang mga built-in, kaya panatilihin ang mga nabuong entry na `best`/`balanced`/`cheap`
kung gusto mo pa ang mga ito. Buong sanggunian: [docs/configuration.md](../../docs/configuration.md).

<a id="privacy--security"></a>

## Privacy at seguridad

- **Lokal lang.** Naka-bind ang router sa `127.0.0.1` at sumasagot lang ito sa mga `Host` name na tumuturo sa
  machine na ito (depensa laban sa DNS rebinding).
- **Dalawang secret.** Nakukuha ng mga AI tool ang proxy key (`sk-hub-…`), na gumagana lang sa `/v1/*`. Kailangan ng admin
  API (`/api/*`: mga account, setting, client config) ng hiwalay na admin token
  (`sk-hub-admin-…`) na hindi kailanman isinusulat sa config ng mga tool, at sumasagot lang ito sa mga loopback request
  na walang `Forwarded`/`X-Forwarded-For` header, kaya hindi ito maaabot sa pamamagitan ng mga tunnel. Hindi magagamit ang tumagas na
  config ng tool para basahin o ilihis ang mga provider key mo.
- **Nakatali ang mga key sa endpoint nila.** Kapag pinalitan ang base URL ng account papunta sa ibang host,
  kailangang ilagay muli ang API key nito.
- **Nasa keychain ng OS mo ang mga key** (macOS Keychain, Windows Credential Manager, Secret Service sa Linux).
  Kung walang keychain, mapupunta ang mga key sa isang `0600` na file at babalaan ka ng 9Hub. Tinatandaan ang backend na napili sa
  unang paggamit, kaya hindi "nawawala" ang mga key kapag nagbago ang availability ng keychain. Hindi kailanman
  napupunta ang mga key sa SQLite o sa mga log.
- **Tinatakpan ang mga secret bago umalis.** Pinapalitan ng [Secret Shield](../../docs/secret-shield.md) ang
  mga API key, token, private key, secret sa `.env` at bawat provider key na nakaimbak sa hub ng mga
  placeholder bago mapunta ang request sa anumang provider, at ibinabalik lang ang mga ito sa sagot para sa
  lokal mong tool (mask + restore bilang default, `[shield] mode`). Nasa memory lang ang mapping para sa isang
  request; bilang at uri lang ang nakikita ng mga log at dashboard. Hindi ini-scan ang mga thinking block.
- **Pinipigilan ang mga agent na nawalan ng kontrol.** Nagbababala ang [Runaway Guard](../../docs/runaway-guard.md), saka hinaharang ang
  agent session na paikot-ikot o sobra ang gastos, nasa memory at mula lang sa mga hash.
- **Metadata lang ang nasa mga log.** Iniimbak ng ledger ang model, mga token, gastos, latency, status at route reason,
  hindi ang mga prompt o sagot. Hanggang 300 character lang ang error text mula sa provider at tinatakpan ang anumang
  mukhang key.
- **Opt-in ang read-only na pagbabahagi.** Binabasa lang ng viewer token (`sk-hub-view-…`) ang natakpang
  metadata sa `/view/api/*`, gumagana lang sa computer na ito at sa LAN, may rate limit at nababawi
  gamit ang `9hub share --revoke`.
- **Opt-in ang pampublikong access at hindi kailanman anonymous.** Sa pampublikong host name, kailangan ng dashboard ng
  account (mga session sa `Secure; HttpOnly; SameSite=Strict` cookie, CSRF token, rate limit sa pag-sign in
  at lockout) at kailangan ng `/v1/*` ng hub key. Tinatanggihan doon ang admin token, at tinatanggap lang ang
  proxy key ng owner kung mag-o-opt in ka.
- **Nananatili ang chat sa machine mo.** Itinatabi lang ng Chat screen ng desktop ang mga usapan sa lokal na
  IndexedDB ng app. Ipinapadala ang mga ito sa provider na ka-chat mo at hindi kailanman isinusulat sa mga
  log ng hub o ibinabahagi sa viewer link. Burahin ang usapan at wala na ito.
- **Walang telemetry.** Nakikipag-usap lang ang 9Hub sa mga provider na kino-configure mo: walang analytics,
  walang crash reporting. Ang tanging eksepsiyon ay ang pagsusuri ng [model catalog](../../docs/catalog.md) na puwedeng i-off: isang beses
  kada araw, isang anonymous na `GET` ng pampubliko at naka-sign na file sa GitHub (walang identifier, tanging
  `User-Agent: 9hub/<version>`). I-off ito gamit ang `[catalog] auto_update = false`.

May nakitang kahinaan sa seguridad? Tingnan ang [SECURITY.md](../../SECURITY.md).

<a id="subscriptions--terms-of-service"></a>

## Mga subscription at Terms of Service

**Hindi kailanman binabasa, iniimbak, o ipino-proxy ng 9Hub ang mga OAuth token ng subscription** (Claude Pro/Max, ChatGPT Plus,
at mga katulad nito). Gumagana ito gamit ang mga **opisyal na API key** mula sa bawat provider.

Lisensyado ang mga consumer subscription para sa sariling mga app ng vendor. Halimbawa, hindi pinapayagan ng Anthropic ang
mga third-party tool na mag-route ng request gamit ang credential ng mga planong Free, Pro o Max o mamagitan sa mga
session token ng Claude.ai. Tingnan ang
[Claude Code legal and compliance page](https://code.claude.com/docs/en/legal-and-compliance) ng Anthropic.
Malalagay sa panganib ang account mo kung idadaan sa proxy ang subscription token mo, kaya hindi namin ito ginagawa.

<a id="cli-bridge-experimental-opt-in"></a>

### CLI Bridge (eksperimental, opt-in)

Pinapatakbo ng *CLI Bridge* ang **opisyal na CLI na ikaw mismo ang nag-install, nang walang pagbabago** (Claude Code `claude -p`,
`codex exec`, Gemini CLI), na nagsa-sign in sa sariling proseso ng vendor. Sinisimulan lang ng 9Hub ang CLI
bilang subprocess, sa isang walang-lamang pansamantalang folder na naka-off o limitado ang mga tool ng CLI. Hindi nito kailanman
binabasa ang mga credential file ng CLI.

```sh
claude login                      # the vendor's own sign-in, once
9hub bridge test claude-cli
9hub bridge enable claude-cli   # then use hub/subscription or claude-cli/default
```

Mga tapat na limitasyon: text lang (nilalaktawan bilang default ang bridge para sa mga request na may client tool), ilang
segundong pagsisimula kada request, nagdaragdag ang bawat CLI ng sarili nitong system prompt, mga lokal na request lang, dalawang
sabay na run kada CLI bilang default, at lumalabas ang gastos bilang $0 "subscription". **Pinapatakbo nito ang opisyal mong
CLI; ikaw ang mananagot sa mga tuntunin ng vendor mo, at para ito sa personal at interactive na
paggamit.** Detalye: [docs/cli-bridge.md](../../docs/cli-bridge.md).

<a id="roadmap"></a>

## Roadmap

**Susunod**
- **Awtomatikong reroute kapag umapaw ang context** papunta sa model na may mas malaking context

- **Mga naka-sign na desktop build** (macOS notarization, Windows code signing), saka Homebrew cask para sa desktop app

Hindi saklaw: mga "libreng" provider na galing sa web scraping, MITM interception, muling paggamit ng mga subscription token, mga image/audio endpoint.

<a id="faq"></a>

## Mga madalas itanong

<a id="is-9hub-free-and-open-source"></a>

### Libre at open source ba ang 9Hub?

Oo. MIT ang lisensya ng code at nasa GitHub ito. Walang bayad ang 9Hub mismo: direkta kang nagbabayad sa mga provider
para sa nagamit mo gamit ang sarili mong mga API key, o gumagamit ka ng mga free tier (Cohere, NVIDIA NIM) at
mga lokal na model sa Ollama.

<a id="does-it-send-my-prompts-anywhere-besides-the-provider-i-choose"></a>

### Ipinapadala ba nito ang mga prompt ko sa iba bukod sa pinili kong provider?

Hindi. Walang 9Hub server sa gitna. Tumatakbo ang router sa machine mo, naka-bind sa `127.0.0.1`,
at ipinapadala ang bawat request nang diretso sa provider na pinili ng profile mo. Walang telemetry, at
metadata lang ang iniimbak ng ledger, hindi kailanman ang mga prompt o sagot. Umaalis nga sa machine mo ang prompt na ipinadala sa cloud provider,
dahil kailangan itong basahin ng provider na iyon, pero tinatakpan muna ng [Secret Shield](../../docs/secret-shield.md)
ang mga API key at token na nasa loob nito. Mag-route sa Ollama kung gusto mong manatiling lokal ang lahat.
Tingnan ang [Privacy at seguridad](#privacy--security).

<a id="which-tools-work"></a>

### Aling mga tool ang gumagana?

Awtomatikong kumokonekta ang Claude Code, Codex CLI, OpenCode, Qwen Code, Factory Droid, DeepSeek Harness, Zed, Goose at Aider. May ilang manwal na hakbang ang Cline, Roo
Code, Kilo Code, Continue at Crush na ipi-print ng 9Hub
para sa iyo. Gagana rin ang anumang ibang gumagamit ng OpenAI Chat Completions, OpenAI Responses API o Anthropic
Messages. Hindi gumagana ang Cursor, dahil tinatawag nito ang mga custom endpoint mula sa sarili nitong mga server.
Tingnan ang [Mga suportadong tool](#supported-tools).

<a id="can-i-use-my-claude-or-chatgpt-subscription"></a>

### Magagamit ko ba ang Claude o ChatGPT subscription ko?

Hindi sa pamamagitan ng mga token nito. Gumagana ang 9Hub gamit ang mga opisyal na API key at hindi kailanman binabasa, iniimbak o ipino-proxy
ang mga OAuth token ng subscription. Ang eksperimental at opt-in na [CLI Bridge](#cli-bridge-experimental-opt-in)
ay nagpapatakbo sa halip ng opisyal na CLI na ikaw ang nag-install. Kung hindi iyon, gumamit ng
mga API key, free tier o lokal na model. Tingnan ang
[Mga subscription at Terms of Service](#subscriptions--terms-of-service).

<a id="can-my-team-share-one-hub"></a>

### Puwede bang magsalo sa isang hub ang team ko?

Oo. Patakbuhin ito sa VPS sa [server mode](#run-it-for-your-team-vps--docker):
idinaragdag ng admin ang mga API key na binabayaran ng kumpanya at binibigyan ang bawat tao ng account at hub key na may
sariling limit sa token, USD, rate at model, kasama ang audit log. Mga API key ang ibahagi sa ganitong paraan, hindi mga consumer
subscription: kada tao ang Claude Pro/Max, ChatGPT Plus at mga katulad na plan, kaya
naka-off ang CLI Bridge sa server mode.

<a id="why-rust"></a>

### Bakit Rust?

Nasa harap ng bawat request mo buong araw ang router, kaya dapat itong maliit, predictable at
ligtas. Binibigyan kami ng Rust ng iisang native binary na ~15 MB na gumagamit ng mga 26 MB ng RAM kapag idle, hindi kailangan ng Node o
Docker runtime, at nagbabawal ng `unsafe` na code sa bawat crate. Ang parehong core ang tumatakbo sa loob ng desktop app.

<a id="how-is-this-different-from-calling-providers-directly"></a>

### Paano ito naiiba sa direktang pagtawag sa mga provider?

Isang endpoint at isang lokal na key ang gagamitin mo para sa lahat ng tool, sa halip na isang config kada tool at provider.
Bukod doon: fallback sa iba't ibang tier, provider at key bago ma-stream ang unang byte, Squeeze
para bawasan ang maingay na tool output, savings ledger na may gastos kada request, arawang budget kada tier, at
route reason para sa bawat request.

<a id="can-i-run-it-fully-local"></a>

### Puwede ko ba itong patakbuhin nang ganap na lokal?

Oo. Built-in na provider ang Ollama na hindi kailangan ng key, at nagtatapos na sa `local` na tier ang mga profile na
`hub/balanced` at `hub/cheap`. Gumawa ng profile na Ollama lang ang target at walang request
na aalis sa machine mo.

<a id="are-the-desktop-builds-signed"></a>

### Naka-sign ba ang mga desktop build?

Hindi pa. Magbababala ang OS mo sa unang pagbukas; sundin ang
[Pagbubukas ng hindi naka-sign na desktop app](#opening-the-unsigned-desktop-app), suriin ang SHA-256 sum, o gamitin
na lang ang web app sa browser mo.

<a id="contributing"></a>

## Pag-ambag

Ang pinakamabilis na paraan para tumulong: **magdagdag ng provider o magtama ng presyo ng model. Isang TOML pull request lang iyon.**
Magsimula sa [docs/adding-a-provider.md](../../docs/adding-a-provider.md) at [CONTRIBUTING.md](../../CONTRIBUTING.md).

Mga dokumento (sa Ingles): [Getting started](../../docs/getting-started.md) · [Configuration](../../docs/configuration.md) ·
[Profiles & routing](../../docs/profiles-and-routing.md) · [Squeeze](../../docs/squeeze.md) ·
[Clients](../../docs/clients.md) · [Desktop app](../../docs/desktop.md) · [Remote dashboard](../../docs/remote-dashboard.md) ·
[Architecture](../../docs/architecture.md) · [Admin API](../../docs/admin-api.md) · [Changelog](../../CHANGELOG.md)

<a id="license"></a>

## Lisensya

<a href="https://github.com/9eco"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/images/brand/9eco-logo-dark-bg.svg">
  <img alt="9ECO" src="../../docs/images/brand/9eco-logo-light-bg.svg" width="72">
</picture></a>

Ang [9ECO](https://github.com/9eco) team ang bumubuo ng 9Hub, kasama ang mga ambag mula sa open-source community.

[MIT](../../LICENSE). Hindi sakop ng lisensya ang mga pangalan at logo ng 9Hub at 9ECO; tingnan ang [NOTICE](../../NOTICE) para
rito at para sa mga lisensya ng third party.

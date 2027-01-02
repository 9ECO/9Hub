<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/images/brand/logo-b-lockup-dark-bg.png">
  <img alt="9Hub" src="../../docs/images/brand/logo-b-lockup-light-bg.png" width="360">
</picture>

**AI router ที่ใช้ในที่ทำงานได้จริง**

**สร้างด้วย Rust 🦀** endpoint เดียวในเครื่องสำหรับ Claude Code, Codex, Cline, OpenCode และอื่นๆ

ไบนารี native ไฟล์เดียวขนาดประมาณ 15 MB ปลอดภัยด้านหน่วยความจำ ใช้ RAM ราว 26 MB ตอนไม่มีงาน ไม่ต้องใช้ Node ไม่ต้องใช้ Docker<br>
fallback อัจฉริยะ ใช้ key ได้หลายบัญชี อธิบายได้ว่าทำไมถึงเลือกเส้นทางนั้น และเสีย token น้อยลงกับ output ของ tool ที่รกเกินจำเป็น

[![CI](https://github.com/9eco/9hub/actions/workflows/ci.yml/badge.svg)](https://github.com/9eco/9hub/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/9eco/9hub?include_prereleases&sort=semver)](https://github.com/9eco/9hub/releases)
[![Downloads](https://img.shields.io/github/downloads/9eco/9hub/total)](https://github.com/9eco/9hub/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-dea584?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Platforms](https://img.shields.io/badge/platform-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-lightgrey)](https://github.com/9eco/9hub/releases)
[![GitHub stars](https://img.shields.io/github/stars/9eco/9hub?style=social)](https://github.com/9eco/9hub/stargazers)

[เริ่มต้นอย่างรวดเร็ว](#quick-start) · [ฟีเจอร์](#features) · [ทีม / VPS](#run-it-for-your-team-vps--docker) · [เครื่องมือที่รองรับ](#supported-tools) · [ผู้ให้บริการ](#providers) · [คำถามที่พบบ่อย](#faq) · [Changelog](../../CHANGELOG.md)

[🇬🇧 English](../../README.md) · [🇨🇳 简体中文](README.zh-CN.md) · [🇯🇵 日本語](README.ja.md) · [🇰🇷 한국어](README.ko.md) · [🇪🇸 Español](README.es.md) · [🇧🇷 Português (Brasil)](README.pt-BR.md) · [🇷🇺 Русский](README.ru.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇷 Français](README.fr.md) · [🇻🇳 Tiếng Việt](README.vi.md) · [🇮🇩 Bahasa Indonesia](README.id.md) · 🇹🇭 **ภาษาไทย** · [🇵🇭 Filipino](README.fil.md)

![เว็บแอป 9Hub: หน้าภาพรวม](../../docs/images/overview.png)

</div>

> [!NOTE]
> คำแปลนี้อาจตามหลัง README ภาษาอังกฤษซึ่งเป็นต้นฉบับหลัก หากพบจุดที่ควรแก้ไข ยินดีรับ pull request

> 9Hub เคยใช้ชื่อ **9AIHub** จนถึง v0.3 การตั้งค่า key และประวัติของคุณยังใช้ต่อได้: ดู[วิธีอัปเกรด](../../docs/getting-started.md#upgrading-from-9aihub)
>
> **เร็วๆ นี้:** `npx 9hub` และ Homebrew ระหว่างที่ยังไม่เปิดให้ใช้ ให้ใช้สคริปต์ติดตั้งด้านล่าง
>
> **สถานะ: v0.4** router, CLI, เว็บแอป, แอปเดสก์ท็อป และโหมดเซิร์ฟเวอร์ทำงานได้ครบตั้งแต่ต้นจนจบด้วย API key จาก
> ผู้ให้บริการ 117 ราย (บวกเซิร์ฟเวอร์ในเครื่อง) และเครื่องมือเขียนโค้ด 13 ตัว ซอฟต์แวร์ยังอยู่ในช่วงเริ่มต้น
> จึงอาจมีจุดที่ยังไม่เรียบร้อย และรูปแบบ config อาจเปลี่ยนก่อนถึง 1.0
> แจ้งบั๊กหรือเสนอไอเดียได้ที่ [Issues](https://github.com/9eco/9hub/issues)

**ใหม่ใน v0.4.1:** [อัปเดตราคาและโมเดลของ Gemini](../../CHANGELOG.md) **ใหม่ใน v0.4.0:** [เว็บแอปด้วยคำสั่งเดียว](#1-install) · fallback ที่ดีขึ้นเมื่อโมเดลถูกยกเลิกหรือเต็ม ·
[model radar](../../docs/model-radar.md) **ใหม่ใน v0.3.0:** [ผู้ให้บริการ 118 รายและ `hub/free`](#code-for-free) ·
[บัญชีผู้ใช้ hub key และโดเมนของคุณเอง](#remote-access-accounts-and-hub-keys) ·
[hub ของทีมบน VPS (Docker + HTTPS)](#run-it-for-your-team-vps--docker) ·
[Runaway Guard](#runaway-guard-stop-agents-that-loop) · [Secret Shield](#secret-shield-keys-never-leave-your-machine) ·
[Prove](#prove-the-cheapest-model-that-can-do-your-work) · [ติดตามโควตา](#quota-tracking) ·
[โมเดลคอมโบ](#combo-models) · [routing ที่ทำให้ agent ทำงานต่อได้](#routing-that-keeps-agents-working) ·
[CLI Bridge](#cli-bridge-experimental-opt-in) · [Homebrew](#1-install)
ดู [changelog](../../CHANGELOG.md)

---

<a id="why-9hub"></a>

## ทำไมต้อง 9Hub

คุณใช้ Claude Code ในเทอร์มินัลหนึ่ง ใช้ OpenCode ในอีกเทอร์มินัล และใช้ Cline ใน editor แต่ละตัวต้องการ
key ของตัวเอง base URL ของตัวเอง และไฟล์ config ของตัวเอง พอ key หนึ่งชน rate limit agent ของคุณก็หยุดชะงัก
และถ้าอยากรู้ว่าทั้งหมดนี้เสียเงินเท่าไร คุณต้องเปิด dashboard ถึงห้าหน้า

| ปัญหา | สิ่งที่ 9Hub ทำ |
|---|---|
| ทุกเครื่องมือต้องตั้งค่าแยกกัน | `9hub connect claude-code` เขียน config ให้พร้อมสำรองไฟล์เดิม ส่วน `9hub disconnect` คืนค่ากลับ |
| เจอ 429 ครั้งเดียว agent ก็หยุด | **โปรไฟล์** จะ fallback ข้าม tier และผู้ให้บริการ ก่อนที่ byte แรกจะถึงเครื่องมือของคุณ |
| "ทำไมถึงใช้โมเดล*ตัวนั้น*?" | ทุก request บันทึก **เหตุผล** ที่ถูกส่งไปเส้นทางนั้น: ข้ามตัวเลือกใดบ้าง และเพราะอะไร |
| มีหลาย key สำหรับผู้ให้บริการรายเดียว | **หลายบัญชี** หมุนเวียนแบบ round-robin พร้อม cooldown แยกตาม key ตัวที่ชน rate limit ได้พัก ตัวอื่นทำงานต่อ |
| agent แปะ `git diff`, log การทดสอบ และ log การ build ก้อนใหญ่ลงใน context | **Squeeze** บีบอัด output ของ tool ที่รกก่อนส่ง และไม่แตะผลการอ่านไฟล์เลย |
| ไม่รู้ว่าใช้เงินไปเท่าไร | **บัญชีการประหยัด** ติดตาม token ค่าใช้จ่าย และส่วนที่ Squeeze ประหยัดได้ ทั้งราย request และรายวัน |
| ค่าใช้จ่ายบานปลาย | **งบรายวัน** แยกตาม tier เมื่อ tier ใดถึงเพดาน routing จะย้ายไป tier ถัดไป |

ความเร็วของ proxy ไม่ใช่จุดขายของเรา เพราะ latency มาจากโมเดล ไม่ใช่จาก router ประเด็นสำคัญคือ
ตั้งค่าเสร็จในคำสั่งเดียว routing ที่อธิบายได้ และค่าใช้จ่ายที่มองเห็นได้

<a id="how-it-works"></a>

## หลักการทำงาน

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

1. เครื่องมือของคุณส่ง request ตามปกติในรูปแบบ OpenAI Chat Completions, OpenAI Responses หรือ Anthropic Messages
2. 9Hub แปลง request เป็นรูปแบบภายในเพียงแบบเดียว ใช้ Squeeze กับผลลัพธ์ของ tool แล้วเลือกรายการตัวเลือก
   ตามลำดับจากโปรไฟล์ของคุณ
3. จากนั้นแปลเป็น wire format ของผู้ให้บริการ (OpenAI, Anthropic หรือ Gemini) สตรีมคำตอบกลับมาในรูปแบบ
   *ของเครื่องมือคุณ* และบันทึก metadata ลงในบัญชี SQLite ในเครื่อง

<a id="quick-start"></a>

## เริ่มต้นอย่างรวดเร็ว

<a id="1-install"></a>

### 1. ติดตั้ง

```bash
npx 9hub               # try it: starts the hub and opens the web app
npm install -g 9hub    # keep it: from then on, just type 9hub
```

ไม่มี Node.js ใช่ไหม? ใช้ตัวติดตั้งแทน:

```bash
# macOS and Linux
curl -fsSL https://raw.githubusercontent.com/9eco/9hub/main/install.sh | sh
```

```bat
:: Windows (Command Prompt or PowerShell)
powershell -ExecutionPolicy Bypass -c "irm https://raw.githubusercontent.com/9eco/9hub/main/install.ps1 | iex"
```

เว็บแอปจะเปิดในเบราว์เซอร์ที่ `http://127.0.0.1:31391/` โดยเข้าสู่ระบบให้แล้ว ทุกอย่างทำงานบน
คอมพิวเตอร์ของคุณ ตัวติดตั้งจะตรวจสอบ SHA-256 และไม่ต้องใช้สิทธิ์ผู้ดูแลระบบ

วิธีติดตั้งอื่นๆ:

- **ไบนารีสำเร็จรูป** สำหรับ Linux (x86_64, aarch64), macOS (Intel, Apple Silicon) และ Windows (x86_64)
  แนบอยู่กับ [GitHub Release](https://github.com/9eco/9hub/releases) ทุกรุ่น พร้อมค่า SHA-256
- **จากซอร์สโค้ด** (Rust 1.85 ขึ้นไป ได้เฉพาะ router และ CLI ไม่รวมเว็บแอป):
  `cargo install --locked --git https://github.com/9eco/9hub ninehub` บน Debian/Ubuntu ให้รัน
  `sudo apt-get install pkg-config libdbus-1-dev` ก่อน
- ตัวติดตั้ง **แอปเดสก์ท็อป** (`.dmg`, `.msi`/`.exe`, `.AppImage`/`.deb`) อยู่ในหน้า release เดียวกัน
  ตอนนี้ยังไม่ได้ลงลายเซ็นดิจิทัล
- **Homebrew** (macOS และ Linux เป็น CLI ที่มี dashboard ในตัว):
  `brew install 9eco/tap/9hub` แล้วรัน `9hub` หรือใช้ `brew services start ninehub` ถ้าต้องการให้เริ่มทำงานเมื่อล็อกอินด้วย
  ถ้า brew แจ้งว่าไม่มี tap นี้ แปลว่ายังไม่ได้เผยแพร่ ระหว่างนี้ให้ใช้ไบนารีสำเร็จรูป
  แอปเดสก์ท็อปยังไม่มี cask เพราะยังไม่ได้ลงลายเซ็นหรือ notarize และ
  Homebrew ไม่รับ cask ที่ไม่ผ่านการตรวจของ macOS Gatekeeper
  ([รายละเอียด](../../docs/getting-started.md#homebrew))
- **Docker** (โหมดเซิร์ฟเวอร์ สำหรับ hub ของทีม): `docker pull ghcr.io/9eco/9hub:0.4.1` หรือใช้
  ไฟล์ compose ที่มี HTTPS อัตโนมัติในหัวข้อ [ใช้งานสำหรับทีมของคุณ](#run-it-for-your-team-vps--docker)

<a id="opening-the-unsigned-desktop-app"></a>

#### เปิดแอปเดสก์ท็อปที่ยังไม่ได้ลงลายเซ็น

แอปเดสก์ท็อปยังไม่มี code signing ระบบปฏิบัติการจึงจะเตือนเมื่อเปิดครั้งแรก
ถ้าอยากแน่ใจว่าไฟล์มาจากเราจริง ให้ตรวจค่า SHA-256 จากหน้า release ก่อน

- **macOS:** เปิดไฟล์ `.dmg` ลาก 9Hub ไปที่ Applications แล้วเปิดหนึ่งครั้ง macOS จะบล็อกไว้
  ไปที่ **System Settings → Privacy & Security** เลื่อนลงแล้วคลิก **Open Anyway** จากนั้นกดยืนยัน
  (ตั้งแต่ macOS 15 Sequoia เป็นต้นไป การคลิกขวา → Open ใช้กับแอปที่ไม่ได้ลงลายเซ็นไม่ได้แล้ว)
  ถ้า macOS แจ้งว่าแอป "is damaged" ให้รัน `xattr -dr com.apple.quarantine /Applications/9Hub.app` หนึ่งครั้ง
- **Windows:** SmartScreen จะแสดง "Windows protected your PC" ให้คลิก **More info** แล้วคลิก **Run anyway**
- **Linux:** รัน `chmod +x 9Hub_*.AppImage` แล้วเปิดไฟล์ หรือติดตั้ง `.deb`

ไม่อยากรันแอปที่ไม่ได้ลงลายเซ็น? ใช้เว็บแอปแทนได้ มีหน้าจอเหมือนกันทุกหน้า

<a id="2-run-it-add-a-key-connect-your-tool"></a>

### 2. เปิดใช้งาน เพิ่ม key และเชื่อมต่อเครื่องมือ

```bash
9hub                                          # start the hub and open the web app
echo "$ANTHROPIC_API_KEY" | 9hub add-key anthropic   # key is read from stdin, stored in your OS keychain
9hub connect claude-code                      # point Claude Code at 9Hub (backup + reversible)
```

รีสตาร์ต `claude` แล้วรัน `/status` คุณควรเห็น base URL ของ 9Hub เท่านี้ก็เรียบร้อย
เมื่อเพิ่ม key อื่น (`openai`, `gemini`, `openrouter`, `deepseek`) โปรไฟล์เริ่มต้น `hub/balanced`
จะเริ่มใช้เป็น fallback ทันที

คุณเพิ่ม key และเชื่อมต่อเครื่องมือในเว็บแอปได้เช่นกัน (**Providers** และ **Connect tools**)
hub จะทำงานอยู่เบื้องหลังไปจนกว่าจะรัน `9hub stop` หรือรีสตาร์ตเครื่อง

คู่มือฉบับเต็ม: [docs/getting-started.md](../../docs/getting-started.md)

<a id="cli-at-a-glance"></a>

### สรุปคำสั่ง CLI

| คำสั่ง | หน้าที่ |
|---|---|
| `9hub` / `9hub open [--no-browser]` | เปิดเว็บแอปโดยเข้าสู่ระบบให้แล้ว และเริ่ม hub เบื้องหลังหากยังไม่ทำงาน |
| `9hub stop` | หยุด hub |
| `9hub serve [--host H] [--port P]` | รัน router ในเทอร์มินัลนี้ (service, container, debug) |
| `9hub connect <client>` | ตั้งค่า client ให้ใช้ 9Hub (client แบบอัตโนมัติ) หรือพิมพ์ขั้นตอนที่ต้องทำเองอย่างละเอียด |
| `9hub disconnect <client>` | ลบเฉพาะสิ่งที่ 9Hub เขียนไว้ และคืนค่าที่ถูกเขียนทับ |
| `9hub clients` | แสดง client ที่รองรับ: ตรวจพบ เชื่อมต่อแล้ว อัตโนมัติหรือทำเอง |
| `9hub status` | แสดงว่า router ทำงานอยู่หรือไม่ ที่อยู่ และตัวเลขของวันนี้ |
| `9hub key [--show]` | พิมพ์ client key `sk-hub-…` ในเครื่องของคุณ (ปิดบังไว้ เว้นแต่ใช้ `--show`) |
| `9hub key create\|list\|revoke` | key ที่ hub ออกให้ (`sk-hub-u-…`) พร้อมเพดาน token ค่าใช้จ่าย อัตราการเรียก และโมเดล |
| `9hub user add\|list\|disable\|enable\|delete\|reset-password` | บัญชีสำหรับ dashboard บนเว็บ (owner และบัญชีทั่วไป) |
| `9hub public setup\|status\|stop` | เปิดให้เข้าถึงแบบสาธารณะบนโดเมนของคุณผ่าน Cloudflare Tunnel (ปิดไว้เป็นค่าเริ่มต้น) |
| `9hub add-key <provider> [--label L] [--base-url URL]` | เพิ่มบัญชีผู้ให้บริการ โดยอ่าน key จาก stdin (หรือถามให้กรอก) |
| `9hub providers` | แสดงผู้ให้บริการและบัญชีที่คุณตั้งค่าไว้ |
| `9hub prove scan\|tasks\|run\|report` | Prove: เล่นซ้ำ commit ของคุณเองบนหลายโมเดล แล้วตัดสินด้วย test ของคุณ (`scan` และ `run --dry-run` ฟรี) |
| `9hub doctor [--network]` | ตรวจ config, port, ฐานข้อมูล, secret และการตั้งค่า client ถ้าใส่ `--network` จะส่ง request ทดสอบเล็กๆ ต่อบัญชีด้วย |

<a id="features"></a>

## ฟีเจอร์

<a id="profiles-pick-a-strategy-not-a-model"></a>

### โปรไฟล์: เลือกกลยุทธ์ ไม่ใช่เลือกโมเดล

ส่งชื่อโมเดลเป็น `hub/<profile>` แล้ว 9Hub จะไล่ตาม tier ของโปรไฟล์นั้นตามลำดับ ภายใน tier เดียวกัน
จะลองเป้าหมายทีละตัวตามลำดับ และหมุนเวียนบัญชีของผู้ให้บริการแต่ละรายแบบ round-robin ถ้าส่งชื่อโมเดลเจาะจง
(`anthropic/claude-sonnet-5-6` หรือแค่ `claude-sonnet-5-6`) จะข้ามโปรไฟล์ไป

**`hub/best`**: ใช้โมเดลที่เก่งที่สุดก่อน และ fallback เฉพาะเมื่อล้มเหลว

| Tier | เป้าหมาย |
|---|---|
| frontier | Claude Fable 5.2, GPT-6.3 Astra, Gemini 4 Carbon (เรียกตรง แล้วจึงผ่าน OpenRouter) |
| strong | Claude Opus 5.6, Claude Opus 5.5, Gemini 4 Neon (เรียกตรง แล้วจึงผ่าน OpenRouter) |

**`hub/balanced`** (ค่าเริ่มต้น): โมเดลขนาดกลางที่เก่ง ตามด้วยผู้ให้บริการราคาถูก แล้วจึงเป็นโมเดลในเครื่อง

| Tier | เป้าหมาย |
|---|---|
| primary | Claude Sonnet 5.6, Claude Sonnet 5.5, GPT-6.2 Sol, Gemini Helium (เรียกตรง แล้วจึงผ่าน OpenRouter) |
| cheap | DeepSeek V4 Pro, DeepSeek V4.1 Flash (เรียกตรง แล้วจึงผ่าน OpenRouter), Gemini 3.8 Flash, Claude Haiku 5.5, GPT-6 Luna, … |
| local | Ollama `qwen3-coder`, `qwen3.5` |

**`hub/cheap`**: โมเดลที่ถูกที่สุดเท่าที่ยังทำงานได้ดีก่อน แล้วจึงเป็นโมเดลในเครื่อง

| Tier | เป้าหมาย |
|---|---|
| cheap | DeepSeek V4.1 Flash, Claude Haiku 5.5, GPT-6 Luna, Gemini 3.5 Flash-Lite, DeepSeek V4 Pro (เรียกตรงและผ่าน OpenRouter) |
| local | Ollama `qwen3-coder`, `qwen3.5` |

**`hub/free`**: เฉพาะ free tier อย่างเป็นทางการ เริ่มจากโมเดลเขียนโค้ดฟรีที่เก่งที่สุด แล้วจึงเป็นโมเดลในเครื่อง คิดค่าใช้จ่ายเป็น $0

| Tier | เป้าหมาย |
|---|---|
| free | NVIDIA Kimi K3, NVIDIA DeepSeek V4 Pro, OpenRouter GLM-5.3 `:free`, NVIDIA GLM-5.3, Gemini 3.8 Flash, Cerebras / Groq Qwen 3.8 27B, Cohere Command A+, GPT-OSS 120B (Cerebras, Groq, SambaNova), Requesty Gemma 4 31B, Gemini 3.5 Flash-Lite |
| local | Ollama `qwen3-coder`, `qwen3.5` |

<a id="code-for-free"></a>

### เขียนโค้ดฟรี

`hub/free` ส่งต่อเฉพาะโมเดลที่อยู่ใน free tier อย่างเป็นทางการของผู้ให้บริการ คุณจึงใช้ agent เขียนโค้ดได้
โดยไม่ต้องมีบัตรเครดิต ขอ key เหล่านี้อย่างน้อยหนึ่งตัว (ฟรีทั้งหมด และไม่เกี่ยวข้องกับ token ของ subscription):

| Key | ขอได้ที่ | สิ่งที่ได้ |
|---|---|---|
| NVIDIA API Catalog | [build.nvidia.com](https://build.nvidia.com) | Kimi K3, DeepSeek V4 Pro, GLM-5.3 แบบทดลองใช้ ไม่คิดเงินตาม token (~40 RPM) |
| Google AI Studio | [aistudio.google.com](https://aistudio.google.com) | Gemini 3.8 Flash และ 3.5 Flash-Lite ด้วย key ที่ไม่ผูก billing (เพดานรายวันไม่มาก) |
| Cerebras | [cloud.cerebras.ai](https://cloud.cerebras.ai) | Qwen 3.8 27B และ GPT-OSS 120B ประมาณ 1 ล้าน token/วัน |
| Groq | [console.groq.com](https://console.groq.com) | GPT-OSS และ Qwen 3.8 27B 100 request/วัน ต่อโมเดล |
| OpenRouter | [openrouter.ai](https://openrouter.ai) | โมเดล `:free` เช่น GLM-5.3 50 request/วัน (1,000 หลังเติมเงิน $10) |
| Cohere | [dashboard.cohere.com](https://dashboard.cohere.com) | Command A+ ใช้ฟรีจนถึง rate limit |
| SambaNova, Requesty | [cloud.sambanova.ai](https://cloud.sambanova.ai), [app.requesty.ai](https://app.requesty.ai) | GPT-OSS 120B / Gemma 4 31B เพดานรายวันไม่มาก |

```bash
9hub add-key nvidia        # paste the key when prompted; repeat for each provider
9hub add-key gemini
9hub connect claude-code --map opus=hub/free --map sonnet=hub/free --map haiku=hub/free
```

ตัวกรอง **Providers → Free tier** ในแอปเดสก์ท็อปแสดง free tier ทุกรายการพร้อมขีดจำกัดและ
ลิงก์สมัคร request ที่ผ่าน `hub/free` จะบันทึกเป็น $0 สำหรับโมเดลใน free tier ส่วน
โมเดลเดียวกันที่เรียกด้วยทางอื่น (เช่น `gemini/gemini-3.8-flash` โดยตรง) ยังใช้ราคาแบบเสียเงิน
เพราะ Gemini, Groq และ Cerebras คิดเงิน model id เดียวกันเมื่อใช้ key แบบเสียเงิน free tier เปลี่ยนบ่อยและ
มี rate limit จึงควรเพิ่มผู้ให้บริการหลายรายเพื่อให้ `hub/free` มีที่ fallback และเก็บโมเดลในเครื่องไว้เป็น
tier สุดท้าย

โปรไฟล์เป็น config ธรรมดา: แก้ไขได้ เพิ่มของตัวเองได้ และตั้งงบรายวันแยกตาม tier ได้
รายละเอียด: [docs/profiles-and-routing.md](../../docs/profiles-and-routing.md)

<a id="explainable-routing"></a>

### Routing ที่อธิบายได้

request แต่ละรายการใน log มีเหตุผลของการเลือกเส้นทางกำกับ เช่น:

```
model_map 'claude-*' → hub/balanced; balanced/cheap #2: deepseek/deepseek-flash via 'personal'
(skipped: anthropic key 'work' cooling down 42s for claude-sonnet-5-5, openai/gpt-6.2-sol: no enabled openai account, …)
```

ระบบจำแนกประเภทข้อผิดพลาดก่อนตัดสินใจว่าจะทำอะไร ถ้ายืนยันตัวตนไม่ผ่านหรือโควตาหมด **key นั้น** จะเข้า cooldown
ถ้าชน rate limit จะ backoff เฉพาะ **key และโมเดลนั้น** ถ้าเป็น 5xx หรือ timeout จะ cooldown สั้นๆ ส่วน request ที่ผิดรูปแบบ
จะส่งข้อผิดพลาดกลับให้คุณตามเดิม และไม่ทำให้ key ที่ยังดีอยู่ต้อง cooldown การ fallback เกิดขึ้นเฉพาะก่อนสตรีม
token แรก คุณจึงไม่มีทางได้คำตอบครึ่งหนึ่งจากโมเดลหนึ่งและอีกครึ่งจากอีกโมเดล

<a id="routing-that-keeps-agents-working"></a>

### Routing ที่ทำให้ agent ทำงานต่อได้

- **Session stickiness** เทิร์นถัดไปของบทสนทนาจะไปยัง key และโมเดลเดิมของเทิร์นก่อนหน้า
  ตราบใดที่ยังใช้งานได้ดี prompt cache ของ Anthropic, OpenAI, DeepSeek และ Gemini จึงยัง hit ต่อเนื่อง
  ระบบใช้ session id ของ Claude Code, session id ของ Codex และ `prompt_cache_key` หากมีการส่งมา
  ถ้าไม่มีจะใช้ hash ของช่วงต้นบทสนทนา เก็บเฉพาะ hash ในหน่วยความจำ เป็นเวลาหนึ่งชั่วโมง
- **กู้คืน tool call** เมื่อโมเดลราคาถูกหรือโมเดลเปิดเขียน tool call ออกมาเป็นข้อความ (`<tool_call>…`,
  `[TOOL_CALLS]…`, บล็อก JSON) hub จะแปลงให้เป็น tool call จริงสำหรับ client ของคุณ แต่เฉพาะเมื่อ
  ระบุชื่อ tool ที่ประกาศไว้และ argument ตรงตาม schema เท่านั้น มิฉะนั้นจะปล่อยข้อความไว้ตามเดิม
- **Failover เมื่อคำตอบว่างเปล่า** คำตอบ 200 ที่ไม่มีทั้งข้อความและ tool call จะถูกลองใหม่กับ
  ตัวเลือกถัดไป ก่อนที่จะมีอะไรส่งถึงเครื่องมือของคุณ รวมถึงกรณีสตรีมด้วย

รายละเอียด: [docs/profiles-and-routing.md](../../docs/profiles-and-routing.md#session-stickiness)

<a id="runaway-guard-stop-agents-that-loop"></a>

### Runaway Guard: หยุด agent ที่วนลูป

บางครั้ง agent ก็ติดหล่ม: เรียก tool เดิมด้วย argument เดิมและได้ผลเดิมซ้ำแล้วซ้ำเล่า
หรือ session หนึ่งเผา token เกินงานปกติไปมาก hub เฝ้าดู session ของ agent แต่ละตัว
(เก็บเฉพาะ hash ในหน่วยความจำ) เพื่อหาเทิร์นที่ซ้ำกันทุกประการ (ค่าเริ่มต้น 6 ครั้ง) การส่งเกิน 120 request ต่อ
นาที หรือการใช้เกิน 50 ล้าน token / $20 ใน session เดียว ครั้งแรกจะ **เตือน** (หมายเหตุใน route,
`x-9hub-guard: warn`, dashboard) ถ้ายังวนลูปต่อ จะ **บล็อก** session นั้น 10 นาที
พร้อมข้อผิดพลาดที่ชัดเจนในรูปแบบของเครื่องมือคุณเอง: *"9Hub Runaway Guard stopped this session: … Resume
in the dashboard or wait 10 min."* request ที่ถูกบล็อกจะไม่ไปถึงผู้ให้บริการเลย สั่งให้ทำงานต่อได้จาก
แผง Guard ใน dashboard หรือด้วย `9hub guard resume <id>` และ hub key กำหนดเพดาน session ของตัวเองได้
รายละเอียด: [docs/runaway-guard.md](../../docs/runaway-guard.md)

<a id="secret-shield-keys-never-leave-your-machine"></a>

### Secret Shield: key ไม่ออกจากเครื่องของคุณ

ก่อนส่ง request ขึ้นไปยังผู้ให้บริการ hub จะปิดบัง API key และ token ที่พบใน prompt และผลลัพธ์ของ tool
(OpenAI, Anthropic, Google, AWS, GitHub, Slack, Stripe, JWT, private key, secret ที่มี entropy สูงใน
`.env`, key ของ 9Hub และ key ผู้ให้บริการทุกตัวที่เก็บใน hub โดยเทียบแบบตรงตัว) ด้วย
placeholder ที่คงที่ เช่น `[REDACTED:openai_key:3f2a]` เมื่อโมเดลเขียน placeholder กลับมา (เช่น
agent กำลังเขียนไฟล์ `.env` ของคุณ) hub จะคืนค่าจริงระหว่างทางกลับไปยังเครื่องมือของคุณ รวมถึงตอนสตรีมด้วย
ตารางจับคู่มีอายุแค่ภายใน request นั้น เหตุผลของ route จะแสดง `shield: masked 2 secrets` ส่วน
dashboard นับเฉพาะประเภท ไม่แสดงค่าจริงเลย ตั้งค่าได้ด้วย `[shield] mode = "off" | "mask" | "mask_restore"`
กำหนด pattern ใน allowlist ได้ และบนเซิร์ฟเวอร์สามารถบังคับใช้กับ hub key ได้
รายละเอียด: [docs/secret-shield.md](../../docs/secret-shield.md)

<a id="prove-the-cheapest-model-that-can-do-your-work"></a>

### Prove: โมเดลที่ถูกที่สุดที่ทำงาน*ของคุณ*ได้

benchmark บอกอะไรเกี่ยวกับ codebase ของคุณได้ไม่มาก `9hub prove scan` จะไล่ดูประวัติ git แล้วเลือก
commit ที่แก้ทั้งโค้ดและ test ไปพร้อมกัน จากนั้นตรวจทีละตัวในสำเนาชั่วคราว: test ของ commit นั้น
ต้องไม่ผ่านบน commit แม่ และต้องผ่านบน commit นั้นเอง (ทำสองรอบ เพื่อตัด test ที่ผลไม่แน่นอนออก) ขั้นตอนนี้ไม่เสียเงิน
และไม่ส่งโค้ดของคุณไปไหน `9hub prove run --models a/x,b/y --dry-run` แสดงแผนและประมาณการค่าใช้จ่าย
จากราคาในแคตตาล็อก การรันจริงจะเล่นซ้ำงานบนทุกโมเดลผ่าน hub ด้วย
harness ในตัวแบบเดียวกัน (คำสั่งของโมเดลทำงานใน sandbox ของ Docker หรือ bubblewrap ที่ไม่มีเครือข่าย)
ให้คะแนนทุกครั้งด้วย test ต้นฉบับของ commit แล้ว `9hub prove report` จะแสดงอัตราผ่าน
พร้อมช่วงความเชื่อมั่น 95% ค่าใช้จ่ายต่องานที่ทำสำเร็จ และเวลามัธยฐานของแต่ละโมเดล

**การรันจริงเสียเงินและส่งโค้ดของคุณไปยังโมเดลที่คุณระบุ จึงปิดไว้เป็นค่าเริ่มต้น**
ต้องตั้ง `[prove] allow_paid = true` ระบุ `--budget-usd` อย่างชัดเจน (บังคับใช้ผ่าน hub key ชั่วคราว
ที่ถูกเพิกถอนหลังรันเสร็จ) และใส่ `--yes` รายละเอียด: [docs/prove.md](../../docs/prove.md)

<a id="squeeze-smaller-tool-output-same-signal"></a>

### Squeeze: output ของ tool เล็กลง แต่สาระเท่าเดิม

agent เขียนโค้ดมักแปะ output ดิบของคำสั่งลงใน context: ผล test ที่ผ่าน 300 บรรทัด ความคืบหน้าของ `npm install`
รายการไฟล์แบบ recursive และ diff ขนาดมหึมา Squeeze เขียนผลลัพธ์เหล่านั้นใหม่ก่อนส่งขึ้นไป:
ตัดรหัส ANSI และการวาดแถบความคืบหน้าซ้ำ เก็บ test ที่ไม่ผ่านและตัด test ที่ผ่านออก สรุป
รายการไฟล์ ยุบบรรทัด build ที่ซ้ำกัน และจำกัด output ที่ยาวเกินให้เหลือส่วนต้นกับส่วนท้าย

จาก fixture ที่บันทึกจากงานจริง 10 ชุดของเรา (cargo/pytest/go test, cargo build, npm install, git
diff/status/log, `ls -R`, `rg`) Squeeze ลดข้อความผลลัพธ์ของ tool ได้ **82.6%** โดยรวม (ตั้งแต่ 64%
ถึง 99.6% ต่อ fixture ส่วน `git diff` ได้ 32%) เราจงใจเลือก fixture ที่รกเป็นพิเศษ ใน session จริง
ยังมี system prompt โค้ด และผลการอ่านไฟล์ที่ Squeeze ไม่แตะเลย **ผลต่อ session จึงน้อยกว่านี้มาก:
เป้าหมายการออกแบบคือลด input token ราว 20 ถึง 40% ใน session ของ agent ที่ใช้ tool หนัก**
เรายังไม่ได้ทำ benchmark แบบเต็ม session ให้ถือว่าช่วงนี้เป็นเป้าหมาย ไม่ใช่ผลการวัด

Squeeze **ไม่เคย** แก้ไขผลของ tool อ่านไฟล์ (`Read`, `read_file`, `view`, …) หรือคำสั่งแบบ `cat`/`head`/`sed`
เพราะการเรียก Edit ครั้งถัดไปของ agent ต้องตรงกับ byte เหล่านั้นทุกตัว ข้อผิดพลาดสั้นๆ
(ต่ำกว่า 4,000 อักขระ) จะผ่านไปโดยไม่ถูกแตะ และ output จะไม่มีทางยาวขึ้นกว่าเดิม
รายละเอียด: [docs/squeeze.md](../../docs/squeeze.md)

<a id="savings-ledger"></a>

### บัญชีการประหยัด

ทุก request บันทึก token เข้า/ออก การอ่าน/เขียน cache ค่าใช้จ่าย (จากราคาในไฟล์ TOML ของผู้ให้บริการ)
token ที่ Squeeze ประหยัดได้ และมูลค่าเป็นดอลลาร์ แอปเดสก์ท็อปแสดงยอดรวมของ
วันนี้ 7 วัน และ 30 วัน

<a id="multi-account-round-robin"></a>

### หมุนเวียนหลายบัญชีแบบ round-robin

เพิ่ม key หลายตัวสำหรับผู้ให้บริการรายเดียวกันได้ (`--label work`, `--label personal`) router จะสลับใช้
และติดตามสุขภาพของแต่ละ key: สถานะ cooldown ข้อผิดพลาดล่าสุด latency จำนวนที่สำเร็จและล้มเหลว

<a id="quota-tracking"></a>

### ติดตามโควตา

หน้า **Quota** แสดงว่า key ของผู้ให้บริการและ hub key แต่ละตัวถูกใช้ไปเท่าไรและจะ
รีเซ็ตเมื่อใด พร้อมเตือนที่ 80% ตัวเลขมาจาก header ของ rate limit ที่ผู้ให้บริการส่งมาอยู่แล้ว
(OpenAI, Anthropic, Groq และ API แบบ OpenAI อื่นๆ รวมถึง OpenRouter เมื่อได้ `429`) จาก endpoint ข้อมูล key
ของ OpenRouter และ DeepSeek ถ้าคุณเปิดใช้ หรือจากเพดานที่คุณกรอกเอง (จำนวน request, token หรือดอลลาร์
แบบรายวันหรือรายเดือน พร้อมชั่วโมง วัน และเขตเวลาที่รีเซ็ต) ซึ่ง hub เป็นผู้นับ
key ที่ใช้หมดจะถูกข้ามจนกว่าจะรีเซ็ต hub ไม่เคยเสีย request เพื่อเช็กโควตา และ
ไม่เคยอ่าน token ของ subscription รายละเอียด: [docs/quota.md](../../docs/quota.md)

<a id="combo-models"></a>

### โมเดลคอมโบ

ตั้งชื่อโมเดลของคุณเอง เช่น `my-coder` แล้วกำหนดรายการเป้าหมาย `provider/model` ตามลำดับ
พร้อมกลยุทธ์แบบ fallback, round-robin ถ่วงน้ำหนัก หรือถูกที่สุดก่อน client ใดก็เรียกผ่าน `/v1` ได้
แสดงอยู่ใน `/v1/models` และ allowlist โมเดลของ hub key ก็มีผลกับเป้าหมายในคอมโบด้วย

```sh
9hub combo add my-coder anthropic/claude-sonnet-5-5 openai/gpt-6.2-sol
```

จัดการคอมโบได้ในหน้า **Combos** (ลากเพื่อจัดลำดับ ทดสอบว่าเป้าหมายใดเป็นผู้ตอบ) หรือด้วย
`9hub combo add|list|rm|test` รายละเอียด: [docs/combos.md](../../docs/combos.md)

<a id="decision-router-experimental-off-by-default"></a>

### Decision router (ทดลอง ปิดไว้เป็นค่าเริ่มต้น)

คอมโบที่ใช้กลยุทธ์ `decision` จะถามโมเดลตัดสินใจขนาดเล็กก่อนว่างานนี้ง่ายหรือ
ยาก หนึ่งครั้งต่อ session: งานง่ายไปยังเป้าหมายราคาถูกของคอมโบ งานยากไปยังเป้าหมายที่เก่ง
ถ้า timeout เกิดข้อผิดพลาด หรือมีความมั่นใจต่ำ จะใช้เป้าหมายที่เก่งก่อน ใช้ตัวตัดสินใจในเครื่องได้
([Ollaya](https://github.com/ollaya-dev/ollaya) หรือโมเดลแชตใดก็ได้ผ่าน Ollama) หรือใช้
[TypeSafe Jev](https://docs.typesafe.ai/models) แบบ hosted โดยตรงหรือผ่าน OpenRouter ระบบส่งเพียง
ข้อความสั้นๆ จากข้อความล่าสุดของผู้ใช้ที่ผ่านการปิดบังด้วย Secret Shield แล้ว และจะไม่ส่งเลยถ้า client ส่ง
`x-9hub-shield: off` การเรียกเพื่อตัดสินใจแต่ละครั้งมีแถวของตัวเองในบัญชี คุณจึงเห็นค่าใช้จ่ายของมัน

```sh
9hub combo add auto anthropic/claude-sonnet-5-5@hard deepseek/deepseek-flash@easy --strategy decision
```

เปิดใช้ได้ใน **Settings → Decision router** รายละเอียด: [docs/decision-router.md](../../docs/decision-router.md)

<a id="free-model--price-updates"></a>

### อัปเดตโมเดลและราคาฟรี

โมเดลใหม่ ราคาที่เปลี่ยน context window และ free tier จะมาถึง hub ของคุณในวันเดียวกับที่ถูก merge
โดยไม่ต้องอัปเกรด router อื่นขายสิ่งนี้เป็น subscription แต่ที่นี่ฟรี ทุกการเปลี่ยนแปลงใน
[`providers/`](../../providers/) จะถูกสร้างเป็นแคตตาล็อกที่ลงลายเซ็น hub ตรวจสอบวันละครั้ง ยืนยัน
ลายเซ็น Ed25519 ปฏิเสธไฟล์ที่เก่ากว่าหรือใหญ่เกินไป และเก็บสำเนาล่าสุดที่ใช้ได้ไว้เมื่อออฟไลน์
ระบบอัปเดตเฉพาะข้อมูล: ไม่เปลี่ยน endpoint หรือวิธียืนยันตัวตนของผู้ให้บริการที่คุณใช้อยู่ และ
ไฟล์ผู้ให้บริการของคุณเองมีสิทธิ์เหนือกว่าเสมอ request นี้ไม่ระบุตัวตน (ไม่มี id ไม่มี telemetry) ปิดได้ด้วย
`[catalog] auto_update = false` หรือดูเวอร์ชันและกด **Check now** ได้ที่ **Settings → Model catalog**
และใน `9hub catalog status|update` การตรวจสอบทำงานเฉพาะใน build ที่มี public key ของแคตตาล็อก
จนกว่าผู้ดูแลจะเผยแพร่ key นั้น ([การตั้งค่าสำหรับผู้ดูแล](../../docs/catalog.md#maintainer-setup-one-time))
hub จะไม่ส่ง request ใดๆ และใช้ข้อมูลที่ฝังมาในไบนารี รายละเอียด: [docs/catalog.md](../../docs/catalog.md)

[model radar](../../docs/model-radar.md) ทำงานทุกวันโดยเทียบไฟล์ผู้ให้บริการกับ models.dev แล้วเปิด pull request ที่มีโมเดลใหม่และราคาที่เปลี่ยน เพื่อให้ผู้ดูแลตรวจ

<a id="budgets"></a>

### งบประมาณ

ตั้ง `daily_budget_usd` ให้ tier ใดก็ได้ เมื่อยอดใช้ของวันนี้ใน tier นั้นถึงเพดาน tier นั้นจะ
ถูกข้าม (และเหตุผลของ route จะระบุไว้) จนถึงวันถัดไป

<a id="web-app"></a>

### เว็บแอป

พิมพ์ `9hub` แล้วเว็บแอปจะเปิดในเบราว์เซอร์: ภาพรวม สตรีม request แบบสดพร้อมเหตุผลของ route
แชต ผู้ให้บริการและ key โปรไฟล์ การใช้งาน เชื่อมต่อ client ในคลิกเดียว การตั้งค่า และ command
palette ⌘K เว็บแอปฝังอยู่ในไบนารี `9hub` และให้บริการเฉพาะบนคอมพิวเตอร์ของคุณ เว้นแต่จะเปิด
[การเข้าถึงแบบสาธารณะ](#remote-access-accounts-and-hub-keys)

![request แบบสด](../../docs/images/live.png)

<a id="desktop-app-optional"></a>

### แอปเดสก์ท็อป (ไม่บังคับ)

หน้าจอเดียวกันในแอปถาดระบบ (tray) ที่สร้างด้วย Tauri 2 โดย router ทำงานในโปรเซสเดียวกัน ปิดหน้าต่างแล้ว
router ยังทำงานต่อในถาดระบบ

รายละเอียด: [docs/desktop.md](../../docs/desktop.md)

<a id="sharing-the-web-app-read-only"></a>

### แชร์เว็บแอปแบบอ่านอย่างเดียว

`9hub share` จะพิมพ์
**ลิงก์สำหรับดูอย่างเดียว** ให้อุปกรณ์อื่นในเครือข่ายของคุณ: เห็นการไหลของ request แบบสด การใช้งาน และสุขภาพของผู้ให้บริการ
แต่ไม่เห็น key, prompt หรือการตั้งค่า เพิกถอนได้ทุกเมื่อด้วย `9hub share --revoke`
รายละเอียด: [docs/remote-dashboard.md](../../docs/remote-dashboard.md)

<a id="remote-access-accounts-and-hub-keys"></a>

### การเข้าถึงระยะไกล บัญชีผู้ใช้ และ hub key

ใช้ hub จากที่ไหนก็ได้บนโดเมนของคุณเอง (`https://hub.example.com`) ใน **Settings › Public
access** ให้วาง Cloudflare API token เลือก zone และ subdomain แล้ว hub จะตั้งค่า
Cloudflare Tunnel และ DNS record ให้ โดยใช้ `cloudflared` ที่คุณติดตั้งไว้ ไม่มีการแนบโปรแกรมใดมาให้
ไม่มีโดเมนใช่ไหม? ใช้ tunnel ด่วนของ `trycloudflare.com` แทนได้ การเข้าถึงแบบสาธารณะปิดไว้เป็นค่าเริ่มต้น และ
ไม่มีส่วนใดบนชื่อโฮสต์สาธารณะที่เข้าใช้แบบไม่ระบุตัวตนได้:

- **บัญชีผู้ใช้** owner จะได้ dashboard เต็มรูปแบบหลังเข้าสู่ระบบ (รหัสผ่าน argon2id และเลือกเปิด
  2FA แบบ TOTP ได้) บัญชีทั่วไปที่คุณสร้างจะเห็นการใช้งานของ key ตัวเองและแชตผ่าน key ของตัวเองได้
- **Hub key** (`sk-hub-u-…`) ให้แต่ละคนหรือแต่ละเครื่องมือมี key ของตัวเอง พร้อมเพดาน token
  รายวันและรายเดือน เพดาน USD จำนวน request ต่อนาที glob ของโมเดล และวันหมดอายุ เมื่อเกินขีดจำกัด request จะได้ `429`
  หรือ `403` ในรูปแบบข้อผิดพลาดของ client นั้นเอง พร้อมบอกว่าเกินขีดจำกัดใดและรีเซ็ตเมื่อใด key ถูกเก็บเป็น
  hash แสดงเพียงครั้งเดียว และเพิกถอนได้ทันที หน้า Keys แสดงแถบการใช้งานของแต่ละขีดจำกัด
- **Audit log** ของการเข้าสู่ระบบ การเข้าสู่ระบบที่ล้มเหลว และการเปลี่ยนแปลง key ผู้ใช้ และการตั้งค่า พร้อม
  IP ของ client

รายละเอียด: [docs/remote-access.md](../../docs/remote-access.md)

<a id="run-it-for-your-team-vps--docker"></a>

### ใช้งานสำหรับทีมของคุณ (VPS / Docker)

ใช้ hub เดียวทั้งบริษัท: ผู้ดูแลเพิ่ม API key ของผู้ให้บริการที่บริษัทจ่ายเงิน แล้ว
พนักงานแต่ละคนจะได้บัญชีและ hub key ของตัวเอง พร้อมขีดจำกัดด้าน token, USD, อัตราการเรียก และโมเดล
**โหมดเซิร์ฟเวอร์** ถือว่าทุก request มาจากสาธารณะ: owner ต้องเข้าสู่ระบบ (+ 2FA) เพื่อใช้ dashboard ใช้ hub key
สำหรับ `/v1` ไม่มี admin token ผ่าน HTTP และไม่มี CLI Bridge (subscription เป็นของส่วนบุคคล) key ของผู้ให้บริการ
ถูกเข้ารหัสขณะจัดเก็บด้วยกุญแจที่คุณเก็บไว้นอก data volume บนเซิร์ฟเวอร์ `hub/free` จะข้าม key ทดลองของ NVIDIA NIM และ
Cohere เพราะเงื่อนไขการทดลองครอบคลุมเฉพาะการประเมินของเจ้าของ key เอง ไม่ใช่
hub ที่ใช้ร่วมกันในบริษัท (ผู้ดูแลเลือกเปิดกลับได้)

```sh
git clone https://github.com/9eco/9hub.git && cd 9hub/deploy
cp .env.example .env                                  # HUB_DOMAIN=hub.example.com
mkdir -p secrets && openssl rand -hex 32 > secrets/9hub_secrets_key
sudo chown 10001:10001 secrets/9hub_secrets_key && sudo chmod 400 secrets/9hub_secrets_key
docker compose up -d                                  # 9Hub + Caddy (automatic HTTPS)
docker compose exec 9hub 9hub user add admin --owner
```

ไฟล์ compose จะดึง `ghcr.io/9eco/9hub` (linux/amd64 และ linux/arm64 ล็อกเวอร์ชันได้
ด้วย `NINEHUB_VERSION=0.4.1` ใน `deploy/.env`) image ถูก push โดย workflow ของการ release จึง
ปรากฏหลังไฟล์ release เล็กน้อย ถ้าต้องการ build จาก checkout นี้แทน ให้เอาเครื่องหมายคอมเมนต์ออกจาก
บรรทัด `build:` ใน `deploy/docker-compose.yml`

จากนั้นเข้าสู่ระบบที่ `https://hub.example.com` ถ้าไม่ใช้ Docker: รัน `9hub serve --server --public-url https://hub.example.com`
หลัง TLS reverse proxy ใดก็ได้ ด้วย systemd unit ใน
[`deploy/9hub.service`](../../deploy/9hub.service) เรื่องการสำรองข้อมูล การอัปเกรด การหมุนเวียน key และ firewall:
[docs/server-mode.md](../../docs/server-mode.md)

<a id="supported-tools"></a>

## เครื่องมือที่รองรับ

| Client | การตั้งค่า | วิธีการ |
|---|---|---|
| **Claude Code** | อัตโนมัติ + จับคู่โมเดล | ตั้ง `ANTHROPIC_BASE_URL` และ `ANTHROPIC_AUTH_TOKEN` ใน `~/.claude/settings.json` เลือกจับคู่ tier Opus / Sonnet / Haiku, subagent และโมเดลเริ่มต้นกับเป้าหมายใดของ 9Hub ก็ได้ (`9hub connect claude-code --map opus=hub/best --map haiku=hub/cheap`) |
| **OpenCode** | อัตโนมัติ + จับคู่โมเดล | เพิ่ม provider `9hub` (`@ai-sdk/openai-compatible`), `model` และเลือกเพิ่ม `small_model` ได้ ใน `~/.config/opencode/opencode.json` |
| **Qwen Code** | อัตโนมัติ + จับคู่โมเดล | เพิ่มรายการ `modelProviders.openai` เลือกการยืนยันตัวตนแบบ OpenAI และตั้ง `model.name` ใน `~/.qwen/settings.json` |
| **Factory Droid** | อัตโนมัติ + จับคู่โมเดล | เพิ่มรายการ `9Hub · <model>` ได้สูงสุดสามรายการใน `customModels` ของ `~/.factory/settings.json` |
| **DeepSeek Harness** | อัตโนมัติ | ตั้ง `DEEPSEEK_BASE_URL` และ `DEEPSEEK_API_KEY` ใน `~/.dsh/.env` (`9hub connect dsh`) เส้นทาง DeepSeek ของมันใช้ Anthropic Messages ให้จับคู่ `deepseek-*` ด้วย `model_map` |
| **Zed** | อัตโนมัติ + จับคู่โมเดล | เพิ่ม provider `9Hub` และโมเดลเริ่มต้นใน `settings.json` ของ Zed โดยคงคอมเมนต์ไว้ วาง key ของ hub ครั้งเดียวที่ Settings → AI → LLM Providers |
| **Goose** | อัตโนมัติ + จับคู่โมเดล | เพิ่ม provider `custom_9hub` และเลือกใช้ผ่าน `GOOSE_PROVIDER` และ `GOOSE_MODEL` ใน `~/.config/goose/config.yaml` |
| **Aider** | อัตโนมัติ + จับคู่โมเดล | ตั้ง `openai-api-base`, `openai-api-key` และ `model` (เลือกตั้ง `weak-model` ได้) ใน `~/.aider.conf.yml` |
| **Cline**, **Roo Code**, **Kilo Code** | ทำเอง | ใช้ provider แบบ OpenAI Compatible กับ base URL `http://127.0.0.1:31391/v1` และ key `sk-hub-…` ของคุณ ส่วนขยายเหล่านี้เก็บการตั้งค่าไว้ในพื้นที่จัดเก็บของ editor เราจึงเขียนให้ไม่ได้ |
| **Continue** | ทำเอง | โมเดล `provider: openai` พร้อม `apiBase` ใน `~/.continue/config.yaml` |
| **Crush** | ทำเอง | provider แบบ completions ที่กำหนดเองใน `crushrc` |
| **Codex CLI** | อัตโนมัติ + จับคู่โมเดล | เพิ่ม provider `[model_providers.9hub]` พร้อม `wire_api = "responses"` รวมถึง `model_provider` และ `model` ใน `~/.codex/config.toml` Codex คุยกับ OpenAI **Responses API** ของ 9Hub (`/v1/responses`) ซึ่งส่งต่อไปยังผู้ให้บริการรายใดก็ได้ |
| **Cursor** | ไม่รองรับ | Cursor เรียก endpoint ที่กำหนดเองจากเซิร์ฟเวอร์ของ Cursor จึงเข้าถึง hub บน `127.0.0.1` ไม่ได้ เราไม่รองรับและไม่แนะนำให้เปิด 9Hub สู่อินเทอร์เน็ต |

`connect` จะสำรองไฟล์เดิมหนึ่งครั้ง (`<file>.9hub.bak`) เขียนแบบ atomic ไม่แตะ
ไฟล์ที่ parse ไม่ได้ และบันทึกอย่างละเอียดว่าเปลี่ยนอะไรไปบ้าง เพื่อให้ `disconnect` คืนค่าเฉพาะส่วนนั้น
รายละเอียดและแหล่งอ้างอิงของแต่ละ client: [docs/clients.md](../../docs/clients.md)

เครื่องมืออื่นใดที่ใช้ OpenAI Chat Completions, OpenAI Responses API (แบบ stateless) หรือ Anthropic
Messages ก็ใช้ได้เช่นกัน: ชี้ไปที่
`http://127.0.0.1:31391/v1` (OpenAI) หรือ `http://127.0.0.1:31391` (Anthropic) พร้อม key `sk-hub-…` ของคุณ

<a id="providers"></a>
<a id="supported-providers"></a>

## ผู้ให้บริการที่รองรับ

สร้างจาก [`providers/*.toml`](../../providers/): ผู้ให้บริการแบบ API และในเครื่อง 117 ราย ทั้งหมดอยู่ใน v0.3.0
(รายการ CLI Bridge สามรายการที่ต้องเลือกเปิดเองอธิบายไว้ใน
[CLI Bridge](#cli-bridge-experimental-opt-in)) ตรวจสอบราคาและรายการโมเดลเมื่อ 2026-12-21 และ 2026-12-22
ตารางเต็มพร้อม id, tier, จำนวนโมเดล, free tier และหมายเหตุอยู่ใน
[README ภาษาอังกฤษ](../../README.md#providers)

- **ผู้พัฒนาโมเดล (16):** OpenAI, Anthropic, Google Gemini, xAI, Mistral, Cohere, DeepSeek, Meta, Amazon Nova, AI21, Arcee, Reflection AI, Sakana AI, poolside, WRITER, Upstage
- **Inference ความเร็วสูงและ GPU cloud (27):** Groq, Cerebras, Fireworks, Together, Hyperbolic, Nebius, Chutes, SambaNova, DeepInfra, Novita, Baseten, Parasail, FriendliAI, Crusoe, GMI Cloud, Featherless, Morph, Doubleword, Tenstorrent, W&B (CoreWeave), Prime Intellect, NEAR AI, Phala, Tinfoil, Synthetic, Tinker, Ollama Cloud
- **Gateway และตัวรวมบริการ (13):** OpenRouter, NVIDIA NIM, Vercel AI Gateway, Requesty, Hugging Face, AI/ML API, Kilo, LLM Gateway, OpenCode Console, Abacus.AI, Poe, Venice, Cortecs
- **Hyperscaler และแพลตฟอร์ม (8):** Amazon Bedrock, Azure OpenAI, Cloudflare Workers AI, Oracle OCI, Snowflake Cortex, DigitalOcean, Vultr, Hetzner
- **ยุโรป (8):** Scaleway, OVHcloud, STACKIT, Infomaniak, evroc, Berget, Regolo, CloudFerro
- **จีนและเอเชีย (22):** Qwen (Model Studio, Bailian), Z.ai / Zhipu, Moonshot Kimi (+ China), MiniMax (+ China), SiliconFlow (+ China), StepFun, Baidu Qianfan, Volcano Engine Ark, BytePlus, Tencent TokenHub, Huawei MaaS, SenseNova, Xiaomi MiMo, LongCat, Qiniu, ModelScope, Sarvam
- **เซิร์ฟเวอร์ในเครื่อง ไม่ต้องใช้ key (23):** Ollama, LM Studio, vLLM, llama.cpp, Jan, SGLang, LocalAI, TGI, Docker Model Runner, Xinference, LiteLLM Proxy, KoboldCpp, TabbyAPI, GPT4All, text-generation-webui, Lemonade, mistral.rs, exo, LMDeploy, llamafile, RamaLama, llama-swap, MLX LM

การเพิ่มผู้ให้บริการที่ใช้ wire format ที่มีอยู่แล้ว ใช้แค่ไฟล์ TOML หนึ่งไฟล์กับ Rust หนึ่งบรรทัดใน
รายการที่ฝังมากับระบบ ดู [docs/adding-a-provider.md](../../docs/adding-a-provider.md)

<a id="configuration"></a>

## การตั้งค่า

`config.toml` จะถูกสร้างเมื่อรันครั้งแรก พร้อม key ในเครื่องที่สร้างใหม่และโปรไฟล์ที่มีมาให้

| OS | Config (`config.toml`, `providers/`) | ข้อมูล (`9hub.db`) |
|---|---|---|
| Linux | `~/.config/9hub/` | `~/.local/share/9hub/` |
| macOS | `~/Library/Application Support/9hub/` | ที่เดียวกัน |
| Windows | `%APPDATA%\9hub\` | ที่เดียวกัน |

| ตัวแปร | ผล |
|---|---|
| `NINEHUB_HOME` | เก็บทุกอย่าง (config, ผู้ให้บริการ, ฐานข้อมูล, ไฟล์ secret) ไว้ในไดเรกทอรีเดียวนี้ |
| `NINEHUB_SECRETS=file` | เก็บ API key ใน `secrets.json` สิทธิ์ `0600` แทน keychain ของ OS (เซิร์ฟเวอร์แบบ headless, CI) |
| `NINEHUB_CATALOG_AUTO_UPDATE=0` | ปิดการตรวจแคตตาล็อกที่ลงลายเซ็นรายวัน (มีผลเหนือ `[catalog] auto_update`) |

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

รายการ `profiles` จะแทนที่โปรไฟล์ที่มีมาให้ ดังนั้นให้เก็บรายการ `best`/`balanced`/`cheap` ที่สร้างไว้
หากยังต้องการใช้ เอกสารอ้างอิงฉบับเต็ม: [docs/configuration.md](../../docs/configuration.md)

<a id="privacy--security"></a>

## ความเป็นส่วนตัวและความปลอดภัย

- **เฉพาะในเครื่อง** router bind กับ `127.0.0.1` และตอบเฉพาะชื่อ `Host` ที่ชี้มายัง
  เครื่องนี้ (ป้องกัน DNS rebinding)
- **secret สองตัว** เครื่องมือ AI ได้รับ proxy key (`sk-hub-…`) ซึ่งใช้ได้เฉพาะกับ `/v1/*` ส่วน admin
  API (`/api/*`: บัญชี การตั้งค่า config ของ client) ต้องใช้ admin token แยกต่างหาก
  (`sk-hub-admin-…`) ที่ไม่เคยถูกเขียนลงใน config ของเครื่องมือ และตอบเฉพาะ request จาก loopback
  ที่ไม่มี header `Forwarded`/`X-Forwarded-For` จึงเข้าถึงผ่าน tunnel ไม่ได้ ถ้า config ของเครื่องมือรั่วไหล
  ก็ไม่สามารถใช้อ่านหรือเปลี่ยนเส้นทาง key ของผู้ให้บริการได้
- **key ผูกกับ endpoint ของตัวเอง** ถ้าเปลี่ยน base URL ของบัญชีไปยังโฮสต์อื่น
  ต้องกรอก API key ใหม่
- **key อยู่ใน keychain ของ OS** (macOS Keychain, Windows Credential Manager, Secret Service บน Linux)
  ถ้าไม่มี keychain key จะถูกเก็บในไฟล์สิทธิ์ `0600` และ 9Hub จะเตือนคุณ ระบบจำ backend ที่เลือกไว้
  ตอนใช้ครั้งแรก key จึงไม่ "หายไป" เมื่อสถานะของ keychain เปลี่ยน key ไม่เคย
  ถูกบันทึกลง SQLite หรือ log
- **ปิดบัง secret ก่อนออกจากเครื่อง** [Secret Shield](../../docs/secret-shield.md) แทนที่
  API key, token, private key, secret ใน `.env` และ key ผู้ให้บริการทุกตัวที่เก็บใน hub ด้วย
  placeholder ก่อนที่ request จะไปถึงผู้ให้บริการรายใด และคืนค่าเฉพาะในคำตอบที่ส่งให้
  เครื่องมือในเครื่องของคุณ (ค่าเริ่มต้นคือปิดบังและคืนค่า ตั้งได้ที่ `[shield] mode`) ตารางจับคู่อยู่ในหน่วยความจำเพียงหนึ่ง
  request ส่วน log และ dashboard เห็นแค่จำนวนและประเภท ทั้งนี้ไม่มีการสแกนบล็อก thinking
- **หยุด agent ที่ควบคุมไม่อยู่** [Runaway Guard](../../docs/runaway-guard.md) จะเตือนก่อน แล้วจึงบล็อก
  session ของ agent ที่วนลูปหรือใช้เงินเกิน โดยทำงานในหน่วยความจำและใช้เฉพาะ hash
- **log เก็บเฉพาะ metadata** บัญชีเก็บโมเดล token ค่าใช้จ่าย latency สถานะ และเหตุผลของ route
  ไม่เก็บ prompt หรือคำตอบของคุณ ข้อความผิดพลาดจากผู้ให้บริการถูกตัดที่ 300 อักขระ และสิ่งใดที่
  ดูเหมือน key จะถูกปิดบัง
- **การแชร์แบบอ่านอย่างเดียวต้องเลือกเปิดเอง** viewer token (`sk-hub-view-…`) อ่านได้เฉพาะ metadata
  ที่ปิดบังแล้วบน `/view/api/*` ใช้ได้เฉพาะบนคอมพิวเตอร์นี้และใน LAN มี rate limit และเพิกถอนได้
  ด้วย `9hub share --revoke`
- **การเข้าถึงแบบสาธารณะต้องเลือกเปิดเอง และไม่มีการเข้าแบบไม่ระบุตัวตน** บนชื่อโฮสต์สาธารณะ dashboard ต้องใช้
  บัญชี (session ใน cookie แบบ `Secure; HttpOnly; SameSite=Strict`, CSRF token, จำกัดอัตราการเข้าสู่ระบบ
  และล็อกบัญชี) และ `/v1/*` ต้องใช้ hub key admin token จะถูกปฏิเสธที่นั่น และ
  proxy key ของ owner ใช้ได้เฉพาะเมื่อคุณเลือกเปิด
- **แชตอยู่ในเครื่องของคุณ** หน้าแชตในแอปเดสก์ท็อปเก็บบทสนทนาไว้ใน IndexedDB
  ในเครื่องของแอปเท่านั้น บทสนทนาถูกส่งไปยังผู้ให้บริการที่คุณแชตด้วย และไม่เคยถูกเขียนลงใน
  log ของ hub หรือแชร์ผ่านลิงก์สำหรับดู ลบบทสนทนาแล้วก็หายไปเลย
- **ไม่มี telemetry** 9Hub คุยกับผู้ให้บริการที่คุณตั้งค่าไว้เท่านั้น: ไม่มี analytics
  ไม่มีการรายงาน crash ข้อยกเว้นเดียวคือการตรวจ [แคตตาล็อกโมเดล](../../docs/catalog.md) ซึ่งปิดได้: วันละ
  ครั้ง เป็น `GET` แบบไม่ระบุตัวตนไปยังไฟล์สาธารณะที่ลงลายเซ็นบน GitHub (ไม่มีตัวระบุใดๆ มีแค่
  `User-Agent: 9hub/<version>`) ปิดได้ด้วย `[catalog] auto_update = false`

พบช่องโหว่ใช่ไหม? ดู [SECURITY.md](../../SECURITY.md)

<a id="subscriptions--terms-of-service"></a>

## Subscription และข้อกำหนดการให้บริการ

9Hub **ไม่เคยอ่าน จัดเก็บ หรือ proxy OAuth token ของ subscription** (Claude Pro/Max, ChatGPT Plus
และอื่นๆ ที่คล้ายกัน) แต่ทำงานกับ **API key อย่างเป็นทางการ** ของผู้ให้บริการแต่ละราย

subscription สำหรับผู้บริโภคได้รับอนุญาตให้ใช้กับแอปของผู้ให้บริการนั้นเอง ตัวอย่างเช่น Anthropic ไม่อนุญาตให้
เครื่องมือของบุคคลที่สามส่ง request ผ่านข้อมูลรับรองของแพ็กเกจ Free, Pro หรือ Max หรือเป็นตัวกลางของ
session token ของ Claude.ai ดู
[หน้า Claude Code legal and compliance](https://code.claude.com/docs/en/legal-and-compliance) ของ Anthropic
การส่ง token ของ subscription ผ่าน proxy จะทำให้บัญชีของคุณมีความเสี่ยง เราจึงไม่สร้างฟีเจอร์นี้

<a id="cli-bridge-experimental-opt-in"></a>

### CLI Bridge (ทดลอง ต้องเลือกเปิดเอง)

*CLI Bridge* รัน **CLI อย่างเป็นทางการที่คุณติดตั้งเองโดยไม่ดัดแปลง** (Claude Code `claude -p`,
`codex exec`, Gemini CLI) ซึ่งเข้าสู่ระบบผ่านขั้นตอนของผู้ให้บริการเอง 9Hub เพียงเริ่ม CLI
เป็น subprocess ในโฟลเดอร์ชั่วคราวที่ว่างเปล่า โดยปิดหรือจำกัด tool ของ CLI และไม่เคย
อ่านไฟล์ข้อมูลรับรองของ CLI

```sh
claude login                      # the vendor's own sign-in, once
9hub bridge test claude-cli
9hub bridge enable claude-cli   # then use hub/subscription or claude-cli/default
```

ข้อจำกัดแบบตรงไปตรงมา: รองรับเฉพาะข้อความ (request ที่มี tool ของ client จะข้าม bridge เป็นค่าเริ่มต้น) ใช้เวลาเริ่ม
ไม่กี่วินาทีต่อ request CLI แต่ละตัวเพิ่ม system prompt ของตัวเอง รับเฉพาะ request ในเครื่อง รันพร้อมกันได้สอง
งานต่อ CLI เป็นค่าเริ่มต้น และค่าใช้จ่ายแสดงเป็น $0 "subscription" **ฟีเจอร์นี้รัน CLI อย่างเป็นทางการ
ของคุณ คุณเป็นผู้รับผิดชอบต่อข้อกำหนดของผู้ให้บริการ และออกแบบมาสำหรับการใช้งานส่วนตัวแบบโต้ตอบในอัตราปกติ**
รายละเอียด: [docs/cli-bridge.md](../../docs/cli-bridge.md)

<a id="roadmap"></a>

## แผนงาน

**ถัดไป**
- **เปลี่ยนเส้นทางอัตโนมัติเมื่อ context ล้น** ไปยังโมเดลที่มี context ใหญ่กว่า

- **แอปเดสก์ท็อปที่ลงลายเซ็น** (notarization ของ macOS, code signing ของ Windows) แล้วจึงทำ Homebrew cask สำหรับแอปเดสก์ท็อป

อยู่นอกขอบเขต: ผู้ให้บริการ "ฟรี" ที่ได้จากการ scrape เว็บ การดักข้อมูลแบบ MITM การนำ token ของ subscription มาใช้ซ้ำ endpoint ภาพ/เสียง

<a id="faq"></a>

## คำถามที่พบบ่อย

<a id="is-9hub-free-and-open-source"></a>

### 9Hub ฟรีและเป็นโอเพนซอร์สหรือไม่?

ใช่ โค้ดใช้สัญญาอนุญาต MIT และอยู่บน GitHub ตัว 9Hub เองไม่มีค่าใช้จ่าย: คุณจ่ายให้ผู้ให้บริการ
โดยตรงตามที่ใช้ด้วย API key ของคุณเอง หรือใช้ free tier (Cohere, NVIDIA NIM) และ
โมเดลในเครื่องผ่าน Ollama

<a id="does-it-send-my-prompts-anywhere-besides-the-provider-i-choose"></a>

### prompt ของฉันถูกส่งไปที่อื่นนอกจากผู้ให้บริการที่เลือกหรือไม่?

ไม่ ไม่มีเซิร์ฟเวอร์ของ 9Hub คั่นกลาง router ทำงานบนเครื่องของคุณ bind กับ `127.0.0.1`
และส่งแต่ละ request ตรงไปยังผู้ให้บริการที่โปรไฟล์ของคุณเลือก ไม่มี telemetry และ
บัญชีเก็บเฉพาะ metadata ไม่เก็บ prompt หรือคำตอบ แน่นอนว่า prompt ที่ส่งไปยังผู้ให้บริการบนคลาวด์
ต้องออกจากเครื่องของคุณ เพราะผู้ให้บริการต้องอ่านมัน แต่ API key และ token ในนั้นจะถูกปิดบัง
ก่อนด้วย [Secret Shield](../../docs/secret-shield.md) ถ้าอยากให้ทุกอย่างอยู่ในเครื่อง ให้ route ไปที่ Ollama
ดู[ความเป็นส่วนตัวและความปลอดภัย](#privacy--security)

<a id="which-tools-work"></a>

### ใช้กับเครื่องมือใดได้บ้าง?

Claude Code, Codex CLI, OpenCode, Qwen Code, Factory Droid, DeepSeek Harness, Zed, Goose และ Aider เชื่อมต่ออัตโนมัติ ส่วน Cline, Roo
Code, Kilo Code, Continue และ Crush ต้องทำเองไม่กี่ขั้นตอน ซึ่ง 9Hub จะพิมพ์
ให้คุณ เครื่องมืออื่นใดที่ใช้ OpenAI Chat Completions, OpenAI Responses API หรือ Anthropic
Messages ก็ใช้ได้เช่นกัน ยกเว้น Cursor เพราะเรียก endpoint ที่กำหนดเองจากเซิร์ฟเวอร์ของตัวเอง
ดู[เครื่องมือที่รองรับ](#supported-tools)

<a id="can-i-use-my-claude-or-chatgpt-subscription"></a>

### ใช้ subscription ของ Claude หรือ ChatGPT ได้ไหม?

ใช้ผ่าน token ของ subscription ไม่ได้ 9Hub ทำงานกับ API key อย่างเป็นทางการ และไม่เคยอ่าน จัดเก็บ หรือ proxy
OAuth token ของ subscription แต่ [CLI Bridge](#cli-bridge-experimental-opt-in) ซึ่งเป็นฟีเจอร์ทดลองที่ต้องเลือกเปิดเอง
จะสั่งงาน CLI อย่างเป็นทางการที่คุณติดตั้งไว้แทน นอกเหนือจากนั้นให้ใช้
API key, free tier หรือโมเดลในเครื่อง ดู
[Subscription และข้อกำหนดการให้บริการ](#subscriptions--terms-of-service)

<a id="can-my-team-share-one-hub"></a>

### ทีมของฉันใช้ hub ร่วมกันได้ไหม?

ได้ รันบน VPS ใน[โหมดเซิร์ฟเวอร์](#run-it-for-your-team-vps--docker):
ผู้ดูแลเพิ่ม API key ที่บริษัทจ่ายเงิน แล้วให้แต่ละคนมีบัญชีและ hub key ที่มี
ขีดจำกัดด้าน token, USD, อัตราการเรียก และโมเดลของตัวเอง พร้อม audit log ให้แชร์ API key ด้วยวิธีนี้ ไม่ใช่
subscription ส่วนบุคคล: Claude Pro/Max, ChatGPT Plus และแพ็กเกจลักษณะเดียวกันเป็นสิทธิ์รายบุคคล CLI Bridge จึง
ถูกปิดในโหมดเซิร์ฟเวอร์

<a id="why-rust"></a>

### ทำไมต้อง Rust?

router อยู่หน้า request ทุกรายการที่คุณส่งตลอดทั้งวัน จึงควรมีขนาดเล็ก คาดเดาพฤติกรรมได้ และ
ปลอดภัย Rust ให้เราได้ไบนารี native ไฟล์เดียวขนาดประมาณ 15 MB ใช้ RAM ราว 26 MB ตอนไม่มีงาน ไม่ต้องมี
runtime ของ Node หรือ Docker และห้ามโค้ด `unsafe` ในทุก crate แกนเดียวกันนี้ทำงานอยู่ในแอปเดสก์ท็อปด้วย

<a id="how-is-this-different-from-calling-providers-directly"></a>

### ต่างจากการเรียกผู้ให้บริการโดยตรงอย่างไร?

คุณได้ endpoint เดียวและ key ในเครื่องตัวเดียวสำหรับทุกเครื่องมือ แทนที่จะมี config แยกตามเครื่องมือและผู้ให้บริการ
นอกจากนั้นยังมี: fallback ข้าม tier ผู้ให้บริการ และ key ก่อนสตรีม byte แรก, Squeeze
สำหรับตัด output ของ tool ที่รก, บัญชีการประหยัดพร้อมค่าใช้จ่ายต่อ request, งบรายวันต่อ tier และ
เหตุผลของ route สำหรับทุก request

<a id="can-i-run-it-fully-local"></a>

### รันในเครื่องทั้งหมดได้ไหม?

ได้ Ollama เป็นผู้ให้บริการที่มีมาให้และไม่ต้องใช้ key ส่วนโปรไฟล์ `hub/balanced` และ `hub/cheap`
ก็ลงท้ายด้วย tier `local` อยู่แล้ว สร้างโปรไฟล์ที่ชี้ไปยัง Ollama อย่างเดียว แล้วจะไม่มี request ใด
ออกจากเครื่องของคุณ

<a id="are-the-desktop-builds-signed"></a>

### แอปเดสก์ท็อปลงลายเซ็นแล้วหรือยัง?

ยัง ระบบปฏิบัติการจะเตือนเมื่อเปิดครั้งแรก ให้ทำตาม
[เปิดแอปเดสก์ท็อปที่ยังไม่ได้ลงลายเซ็น](#opening-the-unsigned-desktop-app) ตรวจค่า SHA-256 หรือใช้
เว็บแอปในเบราว์เซอร์แทน

<a id="contributing"></a>

## ร่วมพัฒนา

วิธีช่วยที่เร็วที่สุด: **เพิ่มผู้ให้บริการหรือแก้ราคาโมเดล แค่ pull request ไฟล์ TOML เดียว**
เริ่มที่ [docs/adding-a-provider.md](../../docs/adding-a-provider.md) และ [CONTRIBUTING.md](../../CONTRIBUTING.md)

เอกสาร (ภาษาอังกฤษ): [Getting started](../../docs/getting-started.md) · [Configuration](../../docs/configuration.md) ·
[Profiles & routing](../../docs/profiles-and-routing.md) · [Squeeze](../../docs/squeeze.md) ·
[Clients](../../docs/clients.md) · [Desktop app](../../docs/desktop.md) · [Remote dashboard](../../docs/remote-dashboard.md) ·
[Architecture](../../docs/architecture.md) · [Admin API](../../docs/admin-api.md) · [Changelog](../../CHANGELOG.md)

<a id="license"></a>

## สัญญาอนุญาต

<a href="https://github.com/9eco"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/images/brand/9eco-logo-dark-bg.svg">
  <img alt="9ECO" src="../../docs/images/brand/9eco-logo-light-bg.svg" width="72">
</picture></a>

9Hub พัฒนาโดยทีม [9ECO](https://github.com/9eco) ร่วมกับผู้มีส่วนร่วมจากชุมชนโอเพนซอร์ส

[MIT](../../LICENSE) สัญญาอนุญาตนี้ไม่ครอบคลุมชื่อและโลโก้ของ 9Hub และ 9ECO ดู [NOTICE](../../NOTICE) สำหรับเรื่องนี้
และสัญญาอนุญาตของบุคคลที่สาม

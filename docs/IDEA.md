# apiconf - Core Idea

## The Problem

**What specific problem does this solve?**

API keys scattered across multiple projects, stored inconsistently (plain text .env files, environment variables, hardcoded), with no unified way to manage multiple keys per provider or map keys to specific applications.

**Who has this problem?**

Developers running multiple LLM-powered tools and projects. Each uses different providers (OpenAI, Anthropic, Ollama, Google, ElevenLabs) and different SDKs. They may have multiple keys per provider (personal, work, per-project) that collide on standard env var names like `ANTHROPIC_API_KEY`.

**How do they solve it today?**

- Copy-paste `.env` files per project
- Duplicate config blocks in each app's config
- Manual updates across all projects when keys rotate
- Hope that `ANTHROPIC_API_KEY` doesn't collide between projects
- Mix of 1Password lookups, plain text files, and shell history

## The Solution

**Core Value Proposition**

Unified API key management: centralized storage, predictable naming, CLI access, and library integration. One tool that handles key storage AND configuration mapping.

**Key Differentiators**

- **Two-tier model**: Keys (raw credentials with names) and Apps (profiles that select which keys to use) — solves the multi-key-per-provider collision problem
- **Convention is the API**: Canonical provider names (`anthropic`, `openai`) map predictably to accessors and env vars
- **Both CLI and library**: Shell workflows get `eval $(apiconf env momentum)`, code gets `load("momentum")`
- **Simple security model**: File permissions (chmod 600) protect config, same as SSH keys — no encryption ceremony

## System Flow (Initial Sketch)

1. User adds key: `apiconf keys add anthropic` → prompts for key value → encrypts and stores
2. User creates app profile: `apiconf apps create momentum` → creates empty profile
3. User associates keys: `apiconf apps add momentum anthropic` → links key to app
4. At runtime (shell): `eval $(apiconf env momentum)` → exports `ANTHROPIC_API_KEY=sk-xxx`
5. At runtime (code): `load("momentum")` → returns config object with `config.anthropic`

## User Experience Vision

**Primary User Journey**

1. Install apiconf, run `apiconf init` to add existing keys
2. Create app profiles that select which keys each app uses
3. Replace scattered .env files with `apiconf env <app>` or `load("app")`

**Core User Workflows**

- **Adding a key**: `apiconf keys add anthropic` — interactive prompt for value
- **Creating app profile**: `apiconf apps create myapp` then `apiconf apps add myapp anthropic`
- **Quick add**: `apiconf add anthropic --app momentum` — add key and associate in one step
- **Using in code**: `from apiconf import load; config = load("momentum")`
- **Using in shell**: `eval $(apiconf env momentum)`

**Success Criteria**

- Existing apps (prismis, llm-summarizer, etc.) migrated to use apiconf
- New apps require zero local key management — just import and call
- Key rotation is a single update, all apps get new key automatically

## MVP Definition

**What is the absolute minimum viable version?**

CLI that can store encrypted keys, create app profiles, and export env vars. Library that can load app configs. Single-user, local only.

**MVP Scope**

- `apiconf keys add <provider>` — store encrypted key
- `apiconf keys list` — show stored keys
- `apiconf apps create <name>` — create app profile
- `apiconf apps add <app> <provider>` — link key to app
- `apiconf env <app>` — output export statements
- Python `load("app")` — return config dict

**MVP Constraints**

- Single user, single machine (no sync/sharing)
- File permissions protect config (chmod 600) — no encryption
- Hardcoded provider registry (anthropic, openai, google-gemini, elevenlabs)
- Config at `~/.config/apiconf/` (XDG)

**Post-MVP Evolution**

- TypeScript library
- `apiconf init` interactive setup wizard
- Provider registry extensibility
- Key metadata (created date, notes, last used)

## Features Status

**Status Legend:**

- 📋 **Planned** - Feature defined and ready for iteration planning
- 🔄 **In Progress** - Feature currently being developed
- ✅ **Built** - Feature completed and shipped

**Current Features:**

- 🔄 CLI key management (keys add/list) — iteration-1
- 🔄 CLI app profile management (apps create/add/show) — iteration-1
- 🔄 CLI env export (env <app>) — iteration-1
- 🔄 Provider registry with canonical names — iteration-1
- 🔄 Python library (load, get_key) — iteration-1
- 🔄 TypeScript library (load, getKey) — iteration-1

## Technical Approach

**Architecture Decision**

- [x] **Single Tool/Application** - CLI binary + language libraries that read the same config

**Why this approach?**

CLI is primary interface for key management (interactive prompts for secrets). Libraries provide code access to the same encrypted store. Same source of truth, different access patterns.

**Dependencies & Prerequisites**

- TOML for config format
- No external services — pure local storage

**Data Requirements**

- Config file: `~/.config/apiconf/config.toml` (keys + app profiles, chmod 600)

**Key Technical Constraints**

- Provider names are canonical and enforced
- CLI must work without language runtimes (compiled binary)
- Config file protected by file permissions (like SSH keys)

## Technical Architecture (Tentative)

**Data Design (Draft)**

```toml
# ~/.config/apiconf/config.toml (chmod 600)

# === KEYS (credentials with names) ===
[keys.anthropic]
provider = "anthropic"
value = "sk-ant-xxx"

[keys.anthropic-momentum]
provider = "anthropic"
value = "sk-ant-yyy"

[keys.openai]
provider = "openai"
value = "sk-xxx"

# === APPS (profiles that pick keys) ===
[apps.momentum]
anthropic = "anthropic-momentum"
openai = "openai"

[apps.prismis]
anthropic = "anthropic"
openai = "openai"
```

**Provider Registry (Built-in)**

| Provider | Env Var | Notes |
|----------|---------|-------|
| anthropic | ANTHROPIC_API_KEY | |
| openai | OPENAI_API_KEY | |
| google-gemini | GOOGLE_API_KEY | Gemini API |
| elevenlabs | ELEVENLABS_API_KEY | |
| ollama | (none) | Uses api_base only |

**Component Architecture (Working Model)**

- **CLI binary**: Rust, handles key management and env export
- **Python library**: Reads config.toml, returns config
- **TypeScript library**: Same as Python, different language

**Tool/Technology Stack**

- CLI: Rust (clap for CLI, toml crate for config)
- Python: tomllib (stdlib 3.11+)
- TypeScript: smol-toml

## Open Questions

**Technical Questions**

- Should provider registry be extensible (user-defined providers)?
- How to handle providers with multiple services (google-gemini vs google-maps)?

**Operational Questions**

- How to handle key rotation notifications?
- Should there be a "last used" timestamp on keys?

## Risks and Assumptions

**Key Assumptions**

- Users willing to consolidate keys to `~/.config/apiconf/`
- File permissions (chmod 600) provide adequate security for local use
- Canonical provider names cover most use cases

**Primary Risks**

- If provider registry is too rigid, users can't add custom providers
- Config file readable by any process running as user (same risk as .env files)

---

## Evolution Notes

- **Origin**: Started as llmconf pivot — llmconf was a config mapper, apiconf adds centralized key storage
- **Key insight**: Two-tier model (keys + apps) solves the multi-key-per-provider collision
- **Exploration**: See `reference/technical/explorations/llmconf/apiconf-pivot.md`
- **2026-02-04**: Dropped age encryption — file permissions (chmod 600) sufficient for single-user local tool, same security model as SSH keys

---
type: architecture
subtype: decisions
project: "apiconf"
status: active
created: "2026-03-30"
updated: "2026-08-31"
tags: [architecture, decisions]
---

# Decisions

Architectural decisions and their rationale. Most recent first.

## Durable Config Writes with fsync Fallback (CLI v0.2.1)

**Context:** The CLI's atomic config write (`config.rs::save`) calls `sync_all()` (F_FULLFSYNC on macOS) before the rename. Some filesystems — e.g. SMB shares — return ENOTSUP/EOPNOTSUPP (errno 45/95) for F_FULLFSYNC, which aborted the save.
**Choice:** On errno 45 or 95, fall back to a plain `libc::fsync` on the file descriptor instead of failing; any other error still propagates. Added the `libc` crate dependency for this.
**Why:** Durability must still reach the kernel buffer on filesystems that don't support full barrier fsync, rather than refusing to write the config at all. CLI bumped to 0.2.1 (TS/Python remain 0.2.0).

## Punt on Scope Expansion

**Context:** apiconf works as a general credential store, and the `[apps.*]` section is recognized as trying to do too much. Question of whether to expand scope immediately.
**Choice:** Wait. Don't expand into a general service registry until config sprawl pain is clearer.
**Why:** Premature abstraction risk — the problem is real but the solution shape isn't clear yet. Let pain define the abstraction.

## Proxy-Wrapped AppConfig (v0.1.1)

**Context:** TS `AppConfig` returned `undefined` for unknown provider access, while Python raised `AttributeError`. Inconsistent cross-language behavior.
**Choice:** Wrap TS `AppConfig` in a Proxy that throws on unknown property access.
**Why:** Cross-language consistency — both implementations now fail loudly on bad access instead of silently returning nothing.

## Open Provider Model (v0.2.0)

**Context:** Hardcoded provider registry prevented using apiconf for any API key not in the curated list. Real usage (Brave API key) exposed this as an artificial limitation.
**Choice:** Replace closed validation gate with open hint table. Any string is a valid provider. Three-tier env var resolution: explicit TOML field > known default > convention mapping.
**Why:** The TOML data layer was already generic — only the code was the bottleneck. This makes the tool match its name. Known defaults kept as convenience, not enforcement.

## Security Hardening (v0.1.1)

**Context:** Initial release needed security review before publishing.
**Choice:** Redacted Debug output for Key struct, directory permissions (0o700), NUL byte validation, onWarn handler, Proxy-wrapped AppConfig, evicted tracked node_modules.
**Why:** Config file contains secrets. Same security model as SSH keys — permissions-based protection, no secrets in logs.

## TOML Config Format

**Context:** Needed a human-readable, editable config format for API keys.
**Choice:** Single TOML file at `~/.config/apiconf/config.toml` with `[keys.*]` and `[apps.*]` sections.
**Why:** TOML is readable, widely supported (stdlib in Python 3.11+, smol-toml for TS, toml crate for Rust). XDG-compliant path. Single file is simpler than per-project configs for credentials.

## Two-Tier Keys/Apps Model

**Context:** Developers running multiple LLM-powered tools often need more than one key per provider — personal, work, per-project — which collide on standard env var names like `ANTHROPIC_API_KEY`. A flat store keyed only by provider name can't represent that. apiconf originated as a pivot from llmconf (a config mapper); apiconf layered centralized key storage on top of the same idea.
**Choice:** Split the config into two layers: `[keys.*]` holds named credentials (raw value + provider tag), `[apps.*]` holds profiles that map a provider to which named key that app should use.
**Why:** Decouples "which credential exists" from "which app uses it," so one provider can have multiple named keys without any implicit default. This is the mechanism that makes the "convention is the API" model (canonical provider names → predictable accessors/env vars) actually work under multi-key-per-provider conditions — captured retroactively here from `docs/IDEA.md`, the project's founding vision doc, since it predates and motivates every other TOML-shape decision in this log.

## Multi-Language Implementation

**Context:** API keys need to be accessible from different language ecosystems.
**Choice:** Three independent implementations (TypeScript, Python, Rust CLI) reading the same config file.
**Why:** Each language gets native ergonomics. Shared config file is the integration point, not IPC or FFI.

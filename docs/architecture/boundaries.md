---
type: architecture
subtype: boundaries
project: "apiconf"
status: active
created: "2026-03-30"
updated: "2026-04-07"
tags: [architecture, boundaries]
---

# Boundaries

Interface contracts between components and external systems.

## TOML Config File Format

**Between:** All components ↔ User's config file
**Contract:**
- Keys live under `[keys.<name>]` with required `provider` and `value` fields, optional `env_var`
- Apps live under `[apps.<name>]` with `provider = "key_name"` mappings
- File path is always `~/.config/apiconf/config.toml`
- File permissions: 0o600 (read/write owner only)
**Constraints:** Adding new fields to key config must use `#[serde(default)]` or equivalent — existing configs without the field must parse cleanly.

## Library Public API (TypeScript)

**Between:** TypeScript library ↔ npm consumers (llm-core, sable hooks)
**Contract:**
- `load(appName)` returns `AppConfig` proxy with string-indexed access
- `getKey(keyName)` returns raw key value
- `getConfigPath()` returns resolved config file path
- `loadConfig()` returns raw parsed TOML config
- `onWarn(handler)` replaces default warning behavior (default: `console.warn`)
- `KNOWN_DEFAULTS`, `resolveEnvVar`, `isKnownProvider`, `listProviders` exported
- Error classes: `ApiconfError`, `AppNotFoundError`, `ConfigNotFoundError`, `KeyNotFoundError`, `ParseError`
- Types: `AppConfig`, `RawConfig`, `RawKey`, `RawApp`, `ProviderInfo`
- `VERSION` exported as string
**Constraints:** Published as `@voidwire/apiconf`. Semver governs breaking changes.

## Library Public API (Python)

**Between:** Python library ↔ pip consumers
**Contract:**
- `load(app_name)` returns `AppConfig` with attribute access
- `get_key(key_name)` returns raw key value
- Error classes: `ApiconfError`, `AppNotFoundError`, `ConfigNotFoundError`, `KeyNotFoundError`, `ParseError`
- `__version__` available
- Does NOT export provider registry functions (asymmetry with TS — Python consumers use keys directly)
**Constraints:** Not yet published to PyPI. API mirrors TypeScript semantics for loader functions.

## CLI Commands

**Between:** Rust CLI ↔ User shell
**Contract:**
- `apiconf keys add <provider>` — accepts any provider string
- `apiconf env <app>` — outputs `export VAR=VALUE` statements using three-tier resolution
- Exit code 1 for user errors, 2 for system errors
**Constraints:** `apiconf env` output is eval-safe (shell-escaped values in single quotes).

## Downstream Consumers

**Between:** apiconf ↔ llm-core, sable hooks
**Contract:** Consumers import from `@voidwire/apiconf` and call `load()`. v0.2.0 renamed `isValidProvider` → `isKnownProvider` and `PROVIDERS` → `KNOWN_DEFAULTS`.
**Constraints:** Consumers using v0.1.x imports will break on v0.2.0. Need to update `^0.1.0` ranges to `^0.2.0`.

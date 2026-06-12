# apiconf Architecture Briefing

## Project Purpose
Unified API key management library. Stores credentials in a single TOML config file (`~/.config/apiconf/config.toml`) and provides access from the CLI, Python, and TypeScript. Open provider model — any API key works without code changes.

## Component Map
```markdown
- **TypeScript Library** ↔ `load()` / `getKey()` for Node/Bun consumers ↔ `@voidwire/apiconf` on npm
- **Python Library** ↔ `load()` / `get_key()` for Python consumers ↔ `apiconf` on PyPI (not yet published)
- **Rust CLI** ↔ `apiconf` command for key/app management and env export ↔ `cargo install --path .`
- **Provider Registry** ↔ Known defaults table + three-tier env var resolution
- **TOML Config** ↔ Single source of truth for all keys and app profiles ↔ `~/.config/apiconf/config.toml`
```

## Key Boundaries
- **TOML Config File Format** ↔ All components ↔ User's config file
  - Keys live under `[keys.<name>]` with required `provider` and `value` fields, optional `env_var`
  - Apps live under `[apps.<name>]` with `provider = "key_name"` mappings
  - File path is always `~/.config/apiconf/config.toml`
  - File permissions: 0o600 (read/write owner only)
- **Library Public API (TypeScript)** ↔ npm consumers ↔ `@voidwire/apiconf`
  - `load(appName)` returns `AppConfig` proxy with string-indexed access
  - `getKey(keyName)` returns raw key value
  - `getConfigPath()`, `loadConfig()`, `onWarn(handler)` exported
  - `KNOWN_DEFAULTS`, `resolveEnvVar`, `isKnownProvider`, `listProviders` exported
  - Error classes: `ApiconfError`, `AppNotFoundError`, `ConfigNotFoundError`, `KeyNotFoundError`, `ParseError`
  - Types: `AppConfig`, `RawConfig`, `RawKey`, `RawApp`, `ProviderInfo`
  - `VERSION` exported as string
- **Library Public API (Python)** ↔ pip consumers ↔ `apiconf` on PyPI (not yet published)
  - `load(app_name)` returns `AppConfig` with attribute access
  - `get_key(key_name)` returns raw key value
  - Error classes: `ApiconfError`, `AppNotFoundError`, `ConfigNotFoundError`, `KeyNotFoundError`, `ParseError`
  - Does NOT export provider registry (asymmetry with TS)
  - `__version__` available
- **CLI Commands** ↔ User shell ↔ `apiconf keys add <provider>` and `apiconf env <app>`
  - `apiconf keys add <provider>` — accepts any provider string
  - `apiconf env <app>` — outputs `export VAR=VALUE` statements using three-tier resolution
  - Exit code 1 for user errors, 2 for system errors
- **Downstream Consumers** ↔ llm-core, sable hooks ↔ `@voidwire/apiconf`
  - Consumers import from `@voidwire/apiconf` and call `load()`
  - v0.2.0 renamed `isValidProvider` → `isKnownProvider` and `PROVIDERS` → `KNOWN_DEFAULTS`
  - Consumers using v0.1.x imports will break on v0.2.0. Need to update `^0.1.0` ranges to `^0.2.0`

## Recent Decisions
- **Open Provider Model (v0.2.0)**: Replace closed validation gate with open hint table. Any string is a valid provider. Three-tier env var resolution: explicit TOML field > known default > convention mapping.
- **Security Hardening (v0.1.1)**: Redacted Debug output for Key struct, directory permissions (0o700), NUL byte validation, onWarn handler, Proxy-wrapped AppConfig, evicted tracked node_modules.
- **TOML Config Format**: Single TOML file at `~/.config/apiconf/config.toml` with `[keys.*]` and `[apps.*]` sections.
- **Multi-Language Implementation**: Three independent implementations (TypeScript, Python, Rust CLI) reading the same config file.

## Gotchas
- **Permissions**: The TOML config file must be readable and writable only by the owner (permissions: 0o600).
- **Provider String**: Any string can be used as a provider, but known defaults are just hints, not gates.
- **CLI Commands**: `apiconf keys add <provider>` accepts any string, but `apiconf env <app>` requires a valid app name.
- **Versioning**: Updating from v0.1.x to v0.2.0 requires changing imports to reflect API changes.

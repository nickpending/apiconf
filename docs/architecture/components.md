---
type: architecture
subtype: components
project: "apiconf"
status: active
created: "2026-03-30"
updated: "2026-06-12"
tags: [architecture, components]
---

# Components

Registry of all system components.

## TypeScript Library

**Purpose:** Load API keys from shared config for Node.js/Bun applications.
**Key files:** `typescript/src/index.ts` (public entry/exports), `typescript/src/loader.ts`, `typescript/src/providers.ts`, `typescript/src/errors.ts`, `typescript/src/types.ts`
**Connections:** Reads TOML config. Published as `@voidwire/apiconf` on npm.

## Python Library

**Purpose:** Load API keys from shared config for Python applications.
**Key files:** `python/src/apiconf/__init__.py` (public exports), `python/src/apiconf/loader.py`, `python/src/apiconf/providers.py`, `python/src/apiconf/exceptions.py`
**Connections:** Reads TOML config. Published as `apiconf` on PyPI (not yet published).

## Rust CLI

**Purpose:** Manage keys/apps and export environment variables from the command line.
**Key files:** `cli/src/main.rs`, `cli/src/lib.rs` (module root), `cli/src/commands/` (apps, env, keys), `cli/src/providers.rs`, `cli/src/config.rs`, `cli/src/error.rs`
**Connections:** Reads/writes TOML config. Installed via `cargo install --path .`

## Provider Registry

**Purpose:** Known defaults table mapping provider names to env vars, plus convention fallback.
**Key files:** `typescript/src/providers.ts`, `python/src/apiconf/providers.py`, `cli/src/providers.rs`
**Connections:** Used by CLI for `apiconf env` export. Libraries export it but don't gate on it.

## TOML Config

**Purpose:** Single source of truth for all keys and app profiles.
**Key files:** `~/.config/apiconf/config.toml` (user machine)
**Connections:** Read by all components. Written only by CLI.

---
type: architecture
subtype: overview
project: "apiconf"
status: active
created: "2026-03-30"
updated: "2026-04-07"
tags: [architecture]
---

# apiconf Architecture

Unified API key management library. Stores credentials in a single TOML config file (`~/.config/apiconf/config.toml`) and provides access from the CLI, Python, and TypeScript. Open provider model — any API key works without code changes.

## Principles

- **Config is the authority** — The TOML file owns what providers exist, not code
- **Open by default** — Any provider string is valid; known defaults are hints, not gates
- **Same behavior everywhere** — All three implementations (TS, Python, Rust CLI) follow identical semantics
- **Security through permissions** — Config file is chmod 600, same model as SSH keys

## Components

| Component | Purpose | Detail |
|-----------|---------|--------|
| TypeScript Library | `load()` / `getKey()` for Node/Bun consumers | — |
| Python Library | `load()` / `get_key()` for Python consumers | — |
| Rust CLI | `apiconf` command for key/app management and env export | — |
| Provider Registry | Known defaults table + three-tier env var resolution | — |
| TOML Config | Shared config file read by all components | — |

## Key Decisions

See [decisions.md](decisions.md) for the full decision log.

## Boundaries

See [boundaries.md](boundaries.md) for interface contracts.

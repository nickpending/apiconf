---
type: manifest
project: apiconf
generated: "2026-09-11"
source: /tmp/arch-refresh/apiconf-arch/docs/architecture
reconciled_at: 4150eff7cef977e67ca4aac4798cf7123b6bab19
---

# apiconf Manifest

## Components

- **TypeScript Library** — Load API keys from shared config for Node.js/Bun applications.
- **Python Library** — Load API keys from shared config for Python applications.
- **Rust CLI** — Manage keys/apps and export environment variables from the command line.
- **Provider Registry** — Known defaults table mapping provider names to env vars, plus convention fallback.
- **TOML Config** — Single source of truth for all keys and app profiles.

## Where to look

- Decisions: /tmp/arch-refresh/apiconf-arch/docs/architecture/decisions.md
- Contracts: /tmp/arch-refresh/apiconf-arch/docs/architecture/boundaries.md
- Vision: /tmp/arch-refresh/apiconf-arch/docs/IDEA.md

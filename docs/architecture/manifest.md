---
type: manifest
project: apiconf
generated: "2026-09-14"
source: /Users/rudy/development/projects/apiconf/docs/architecture
reconciled_at: 5cbe473f0319d11d8db565b4b165fc33ed864a03
---

# apiconf Manifest

## Components

- **TypeScript Library** — Load API keys from shared config for Node.js/Bun applications.
- **Python Library** — Load API keys from shared config for Python applications.
- **Rust CLI** — Manage keys/apps and export environment variables from the command line.
- **Provider Registry** — Known defaults table mapping provider names to env vars, plus convention fallback.
- **TOML Config** — Single source of truth for all keys and app profiles.

## Where to look

- Decisions: /Users/rudy/development/projects/apiconf/docs/architecture/decisions.md
- Contracts: /Users/rudy/development/projects/apiconf/docs/architecture/boundaries.md
- Vision: /Users/rudy/development/projects/apiconf/docs/IDEA.md

---
type: manifest
project: apiconf
generated: "2026-09-16"
source: /Users/rudy/development/projects/apiconf/docs/architecture
reconciled_at: 7bb029c970f2072f17ce90f2ad7e3cc9f12366f4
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

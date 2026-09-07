---
type: manifest
project: apiconf
generated: "2026-09-07"
source: /var/folders/8z/4w5h9d0s1dl9l8b2wqsfmvbh0000gn/T/tmp.JDuyM2mvGg/apiconf-arch/docs/architecture
reconciled_at: 505e104e83bbe8ef746fa335dcd69672f2d04309
---

# apiconf Manifest

## Components

- **TypeScript Library** — Load API keys from shared config for Node.js/Bun applications.
- **Python Library** — Load API keys from shared config for Python applications.
- **Rust CLI** — Manage keys/apps and export environment variables from the command line.
- **Provider Registry** — Known defaults table mapping provider names to env vars, plus convention fallback.
- **TOML Config** — Single source of truth for all keys and app profiles.

## Where to look

- Decisions: /var/folders/8z/4w5h9d0s1dl9l8b2wqsfmvbh0000gn/T/tmp.JDuyM2mvGg/apiconf-arch/docs/architecture/decisions.md
- Contracts: /var/folders/8z/4w5h9d0s1dl9l8b2wqsfmvbh0000gn/T/tmp.JDuyM2mvGg/apiconf-arch/docs/architecture/boundaries.md

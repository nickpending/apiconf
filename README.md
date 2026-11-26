# apiconf

<div align="center">

**Unified API key management — one config, every language**

[![Rust](https://img.shields.io/badge/Rust-CLI-000000?style=flat&logo=rust)](https://rustup.rs)
[![Python](https://img.shields.io/badge/Python-3.11+-3776AB?style=flat&logo=python)](https://python.org)
[![TypeScript](https://img.shields.io/badge/TypeScript-Bun-3178C6?style=flat&logo=typescript)](https://bun.sh)
[![npm](https://img.shields.io/npm/v/@voidwire/apiconf?style=flat&label=npm)](https://www.npmjs.com/package/@voidwire/apiconf)
[![License](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

</div>

---

Store your API keys once in `~/.config/apiconf/config.toml`, then access them from the CLI, Python, or TypeScript. No more scattered `.env` files. Config protected with `chmod 600` — same security model as SSH keys.

## 🔑 How it works

**Keys** are named credentials tied to a provider:

```bash
apiconf keys add anthropic          # Prompts for your API key
apiconf keys add openai
```

**Apps** are profiles that select which keys to use:

```bash
apiconf apps create myapp
apiconf apps add myapp anthropic    # Links your anthropic key to myapp
apiconf apps add myapp openai
```

**Use them** from your shell or code:

```bash
# Shell: export as environment variables
eval $(apiconf env myapp)
# exports ANTHROPIC_API_KEY and OPENAI_API_KEY
```

```python
# Python
from apiconf import load
config = load("myapp")
config.anthropic  # your key value
```

```typescript
// TypeScript
import { load } from "apiconf";
const config = load("myapp");
config.anthropic; // your key value
```

## 🎬 Install

### CLI (Rust)

Build from source (requires [Rust](https://rustup.rs/)):

```bash
cd cli && cargo install --path .
```

### Python library

Requires Python 3.11+. Install with [uv](https://docs.astral.sh/uv/):

```bash
cd python && uv sync
```

### TypeScript library

Requires [Bun](https://bun.sh/):

```bash
cd typescript && bun install
```

## ⚙️ Config format

All components read from `~/.config/apiconf/config.toml`, protected with `chmod 600` (same security model as SSH keys).

```toml
[keys.anthropic]
provider = "anthropic"
value = "sk-ant-xxx"

[keys.openai]
provider = "openai"
value = "sk-xxx"

[apps.myapp]
anthropic = "anthropic"
openai = "openai"
```

### Multiple keys per provider

Name keys to distinguish them:

```bash
apiconf keys add anthropic --name anthropic-personal
apiconf keys add anthropic --name anthropic-work
apiconf apps add myapp anthropic --key anthropic-work
```

### Adding a key from a program

`--stdin` reads the key from standard input instead of prompting, so a script or service can store a key without a terminal and without putting it in argv:

```bash
printf '%s' "$KEY" | apiconf keys add anthropic --name anthropic-ci --stdin
```

One trailing newline is dropped. An empty key, or one containing a NUL byte or a line break, is refused. `--stdin` refuses to read from a terminal; drop it to be prompted.

## 📖 CLI reference

```
apiconf keys add <provider> [--name <name>] [--force] [--stdin]
apiconf keys list
apiconf keys remove <name>

apiconf apps create <name>
apiconf apps list
apiconf apps add <app> <provider> [--key <key>]
apiconf apps show <app>
apiconf apps remove <app>

apiconf env <app>
```

## 🔌 Supported providers

| Provider | Environment variable |
|----------|---------------------|
| `anthropic` | `ANTHROPIC_API_KEY` |
| `openai` | `OPENAI_API_KEY` |
| `google-gemini` | `GOOGLE_API_KEY` |
| `elevenlabs` | `ELEVENLABS_API_KEY` |
| `ollama` | `OLLAMA_API_BASE` |

## License

MIT

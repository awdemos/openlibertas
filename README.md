# OpenLibertas

<!-- product-intro-video -->
<a href="https://github.com/awdemos/openlibertas/releases/download/intro-video/awdemos-openlibertas-intro.mp4?v=3"><img src="https://github.com/awdemos/openlibertas/releases/download/intro-video/awdemos-openlibertas-preview.gif?v=3" alt="OpenLibertas intro video preview (click for full video with sound)" width="100%"></a>

<p align="center"><a href="https://github.com/awdemos/openlibertas/releases/download/intro-video/awdemos-openlibertas-intro.mp4?v=3">Watch or download the intro video with sound (MP4)</a> | <a href="https://github.com/awdemos/openlibertas/releases/download/intro-video/awdemos-openlibertas-poster.jpg?v=3">Poster image</a></p>
<!-- /product-intro-video -->


A terminal-based AI chat client written in Rust, inspired by OpenCode (a terminal coding agent). It talks to OpenAI-compatible endpoints, local or remote, and adds tool use, agent personas, session storage, and a keyboard-driven terminal UI.

[![💝 Sponsor this project](https://img.shields.io/badge/💝_Sponsor_this_project-ea4aaa?style=for-the-badge&logo=github&logoColor=white)](https://github.com/sponsors/openlibertas)

OpenLibertas is MIT licensed and free to use. Sponsorship details and the list of supporters are in [SPONSORS.md](SPONSORS.md).

> This project is under active development and has bugs. Pull requests are welcome.

## What it does

- **Multi-provider backends.** Any OpenAI-compatible endpoint works: llama.cpp server, Ollama, vLLM, Kimi, GLM. Provider modules for Anthropic, OpenAI and Gemini also live in the core crate.
- **Built-in tools.** File read/write, find-and-replace, glob, grep, shell, git, web search, URL fetch, tmux, plus agent helpers (`think`, `switch_persona`, `spawn_subagent`). No MCP server needed.
- **MCP tools.** MCP (Model Context Protocol) servers can be registered so their tools are discovered and called alongside the built-ins.
- **Agent personas.** A set of personas in `personas/*.md` shape how the agent plans and works. An orchestrator persona can delegate to specialists mid-task.
- **Sessions.** Save, load, delete and export conversations. Auto-generated names look like `{model}-{YYYY-MM-DD-HHMM}`.
- **Voice.** Speech-to-text (STT) and text-to-speech (TTS) through ElevenLabs, with push-to-talk.
- **Terminal UI.** Slash commands with tab completion, input history, mouse scroll, markdown rendering, in-chat search, and a help panel.
- **HTTP server.** A separate headless binary exposes the same functionality over HTTP, including OpenAI-compatible endpoints.

## Prerequisites

- A Rust toolchain. The workspace uses edition 2021.
- At least one model endpoint: an API key for a hosted provider, or a local server such as llama.cpp or Ollama.
- Optional: an ElevenLabs API key and voice id for voice mode.
- Optional: `tmux` installed if you want the tmux tool.

## Install

The repository root is a virtual Cargo workspace, so install the binary crate directly:

```bash
git clone https://github.com/awdemos/openlibertas.git
cd openlibertas
cargo install --path crates/openlibertas-tui
```

The executable is named after the TUI package and lands in your Cargo bin directory. To build without installing:

```bash
cargo build --release
```

The binary is written under `target/release/` using the package name from `crates/openlibertas-tui/Cargo.toml`.

Note: `Cargo.toml` still declares `https://github.com/openlibertas/openlibertas` in its `repository` field, which does not match this repository.

## Configuration

Config file: `~/.config/openlibertas/config.toml`

Top-level settings:

```toml
model = "qwen2.5-coder:14b"
max_tokens = 4096
auto_save = true

# Optional: ElevenLabs voice
elevenlabs_api_key = "your-key-here"
elevenlabs_voice_id = "your-voice-id"

# Optional: preferred audio input device
input_device = "Bose Bluetooth Speaker"
```

Providers are declared as an array of tables, so keep them in their own block:

```toml
[[providers]]
name = "ollama"
base_url = "http://127.0.0.1:11434/v1"
api_key = "sk-local"
enabled = true
supports_tools = true

[[providers]]
name = "llamacpp"
base_url = "http://localhost:8080/v1"
api_key = "sk-local"
enabled = true
supports_tools = true
```

### Config options

| Option | Default | Description |
|--------|---------|-------------|
| `model` | none | Default model to use |
| `max_tokens` | 2048 | Maximum tokens per response |
| `auto_save` | false | Automatically save conversations |
| `input_device` | none | Preferred audio input device for voice |
| `filter_require_voice_and_tools` | false | Only show models that support both voice and tools |

Environment variables override config values:

- `OPENLIBERTAS_URL` - base URL
- `OPENLIBERTAS_API_KEY` - API key
- `OPENLIBERTAS_MODEL` - default model
- `OPENLIBERTAS_MAX_TOKENS` - max tokens per request

### `supports_tools`

Set `supports_tools = false` for providers without function calling, such as GGUF models served without `--jinja` or older Ollama models. When false, OpenLibertas does not send the `tools` array and falls back to text-based tool instructions.

## Local models with llama.cpp

OpenLibertas works with any OpenAI-compatible API, including the [llama.cpp server](https://github.com/ggml-org/llama.cpp/blob/master/examples/server/README.md).

1. Download a GGUF model (the quantized model format used by llama.cpp), for example Qwen3 or Llama3.
2. Start the server with tool support:

```bash
./llama-server \
  -m Qwen3-8B-Instruct-Q6_K.gguf \
  --host 0.0.0.0 --port 8080 \
  --jinja \
  --ctx-size 8192 \
  --n-gpu-layers -1
```

`--jinja` is required for tool-aware templating. For Qwen models, download `chat_template.jinja` from HuggingFace if needed. See the [llama.cpp function calling docs](https://github.com/ggml-org/llama.cpp/blob/master/docs/function_calling.md).

3. Add the provider block shown above with `base_url = "http://localhost:8080/v1"`.

## Usage

Launch with `openlibertas`. If a previous session exists, startup skips the model menu and goes straight to chat.

### Chat input

- Type normally, `Enter` sends
- `@path/to/file` attaches file content inline, for example `@src/main.rs`
- `/` lists slash commands, `Tab` completes them
- `Up`/`Down` move through input history
- `PageUp`/`PageDown` and mouse wheel scroll chat output
- `Esc` closes panels, cancels streaming, or returns to model selection
- `F1` or `?` toggles the help panel
- `Ctrl+Space` records while held, for push-to-talk voice input
- `Ctrl+Q` quits

### Slash commands

| Command | Description |
|---------|-------------|
| `/help` | Show keyboard shortcuts panel |
| `/tools` | Toggle built-in and MCP tools panel |
| `/model <name>` | Switch to a specific model |
| `/models` | Open the model selection menu |
| `/temp <0.0-2.0>` | Set temperature, for example `/temp 0.2` |
| `/voice` | Toggle voice mode |
| `/voice_device` | Select audio input device |
| `/clear` | Clear the current conversation |
| `/new` | Start a new empty session |
| `/save [name]` | Save the session, auto-naming it if no name is given |
| `/load <name>` | Load a saved session |
| `/sessions` | Open the session manager |
| `/delete <name>` | Delete a saved session |
| `/export <file>` | Export the chat to markdown |
| `/copy [n]` | Copy message n, or the last assistant message, to the clipboard |
| `/mcp` | Toggle the MCP servers panel |
| `/agents` | Open the agent configuration panel |
| `/yolo` | Toggle YOLO mode, which allows write and replace operations without confirmation |
| `/poke` | Toggle poke mode, which sends `[POKE]` when you click the chat output |
| `/quit` | Quit |

### Model selection screen

`Up`/`Down` to navigate, `Enter` to select, `q` to quit. Models from all configured providers are grouped by provider:

```
[LOCAL]
  qwen2.5-coder-14b
  llama3.1-8b
[LLAMACPP]
  Qwen3-8B-Instruct-Q6_K
```

## Agents

1. Open the agent panel with `/agents`.
2. The orchestrator persona is selected by default; it routes work to other personas.
3. Enable agent status and send your request as usual.
4. The active agent calls tools, switches persona when it delegates, and keeps going until the task is done.
5. The header shows agent status. The number after the slash is the iteration cap, which defaults to 10 and stops runaway loops. It is not the number of personas.
6. `Esc` cancels.

Personas are loaded from `personas/*.md` at runtime. The first line is the name (`# Name`) and the rest is the system prompt. Add your own by dropping a new `.md` file in `personas/`.

| Persona | Role | Best for |
|---------|------|----------|
| **Orchestrator** | Central coordinator | Task routing, delegation, verification |
| **Coding** | Implementation specialist | Writing, debugging, refactoring code |
| **Research** | Systematic investigator | External research, source evaluation |
| **Creative** | Creative strategist | Writing, design, brainstorming |
| **Captain** | Task coordinator | Multi-step projects, dependency tracking |
| **Artisan** | Deep autonomous worker | End-to-end implementation, testing |
| **Sage** | Read-only consultant | Architecture review, trade-off analysis |
| **Pathfinder** | External search | Documentation, APIs, library internals |
| **Seeker** | Codebase explorer | Navigation, pattern finding |
| **Witness** | Document analyst | PDFs, images, diagrams |
| **Strategist** | Pre-planning consultant | Scope analysis, phased plans |
| **Examiner** | Plan reviewer | Quality assurance, gap detection |
| **Steward** | Task tracker | Todos, progress, blockers |
| **Visionary** | Strategic architect | Roadmaps, technology strategy |
| **Operative** | Precise executor | Well-defined tasks, methodical execution |

Examples of delegation: "find all TODO comments" goes orchestrator to seeker, then steward tracks and coding implements. "Review this PR for security issues" goes to sage, which is read-only.

## Built-in tools

| Tool | Description |
|------|-------------|
| `shell` | Execute shell commands, with validation |
| `read_file` | Read file contents |
| `write_file` | Write or overwrite files |
| `str_replace_file` | Find and replace in files |
| `glob` | Find files by pattern |
| `grep` | Search file contents |
| `git` | Run git commands |
| `web_search` | Search the web |
| `fetch_url` | Fetch and read a URL |
| `tmux` | Interact with tmux sessions |
| `think` | Reason step by step before acting |
| `switch_persona` | Change agent persona mid-task |
| `spawn_subagent` | Delegate to a specialist agent |

Read-only operations run immediately. Destructive operations such as write and replace require YOLO mode (`/yolo`).

## MCP servers

OpenLibertas reads MCP server definitions from the OpenCode config file at `~/.config/opencode/opencode.json`, reusing that format instead of defining its own. The parsing lives in `crates/openlibertas-core/src/mcp/`.

```json
{
  "mcp": {
    "websearch": {
      "type": "remote",
      "url": "https://mcp.exa.ai/mcp?tools=web_search_exa",
      "enabled": true
    },
    "docker": {
      "type": "local",
      "command": ["npx", "-y", "@swartdraak/docker-mcp-server"],
      "enabled": true
    }
  }
}
```

## Voice mode

Speech-to-text and text-to-speech go through ElevenLabs. The conversation itself stays with your configured provider, local or remote.

- `Ctrl+Space` records while held and sends on release.
- Responses are read aloud with ElevenLabs TTS.
- `/voice` toggles voice mode, `/voice_device` picks the input device and persists it to config.

Set `elevenlabs_api_key` and `elevenlabs_voice_id` in `~/.config/openlibertas/config.toml`.

## HTTP server

```bash
cargo run -p openlibertas-server
# or
PORT=8080 cargo run -p openlibertas-server
```

Set `OPENLIBERTAS_API_KEY` to require Bearer-token authentication on all endpoints.

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/health` | GET | Server and provider health |
| `/api/status` | GET | Current model, provider, message count |
| `/api/history` | GET | Current session messages |
| `/api/clear` | POST | Clear the current session |
| `/api/chat` | POST | Send a message, receive a response |
| `/api/chat/stream` | POST | Stream a response as SSE (server-sent events) |
| `/api/sessions` | GET | List saved sessions |
| `/api/session/save` | POST | Save current session |
| `/api/session/load` | POST | Load a saved session |
| `/api/session/delete` | POST | Delete a saved session |
| `/api/export` | POST | Export session as markdown, json or txt |
| `/api/voice/stt` | POST | Speech-to-text |
| `/api/voice/tts` | POST | Text-to-speech |
| `/v1/chat` | POST | OpenAI-compatible chat completion |
| `/v1/chat/stream` | POST | OpenAI-compatible streaming completion |
| `/v1/models` | GET | List available models |

Export example, matching the port used above:

```bash
curl -X POST http://localhost:8080/api/export \
  -H "Content-Type: application/json" \
  -d '{"format": "markdown"}'
```

## Repository layout

The workspace has three crates:

- `crates/openlibertas-core` - shared library. Provider clients and streaming (`backend/`, with `providers/` and `multi_provider/`), tool definitions and execution (`agent_tools/`), MCP transports and JSON-RPC (`mcp/`), slash command parsing (`commands/`), the agent and completion engine (`engine/`), session storage and export (`session/`, `store.rs`, `export.rs`), config and credentials, and voice (`voice/`).
- `crates/openlibertas-tui` - the terminal application: event loop, app state, layout, markdown rendering, theme, and Ratatui rendering.
- `crates/openlibertas-server` - the Axum-based HTTP server.

`personas/` holds the agent persona markdown files. Other documents in the root include `AGENTS.md`, `ARCHITECTURE_REVIEW.md`, `CHANGELOG.md`, `CONTEXT.md` and `SHIMMY_MODELS.md`.

## License

MIT

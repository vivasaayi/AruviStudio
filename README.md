# Aruvi Studio

Aruvi Studio is a local-first product planning and workflow application with a web interface,
an authenticated mobile API, and MCP.

The Tauri desktop app is deprecated. Its source and release tooling are kept in the
repository for [historical reference](docs/legacy-desktop/README.md).

## Headless server and remote Studio

The Rust server hosts the web application, planner, agents, workflows, mobile API, and HTTP MCP bridge.

```bash
ARUVI_APP_DATA_DIR="$PWD/.aruvi-server" \
ARUVI_WEBHOOK_HOST=127.0.0.1 \
ARUVI_WEBHOOK_PORT=8787 \
ARUVI_MOBILE_API_TOKEN="replace-with-a-long-random-token" \
cargo run --manifest-path src-tauri/Cargo.toml --no-default-features --bin aruvi-studio-server
```

Open `http://127.0.0.1:8787/remote`. The remote interface supports planning, product inspection,
task creation, task approval and execution, workflow-gate actions, delivery status, and artifact
summaries. Keep the server on localhost behind an authenticated HTTPS reverse proxy or private
network when accessing it from an iPad, iPhone, or another computer.

See [Headless AruviStudio deployment](docs/headless-server.md) for Linux VM and service setup.

For local coding models hosted by Aruvi Model Host, see
[Connecting a native Aruvi Model Host](docs/headless-server.md#connecting-a-native-aruvi-model-host).
Model Host manages the models; Studio connects as a client and can bind a
discovered model to its agents.

## MCP

Aruvi Studio now exposes MCP in two ways:

- authenticated HTTP MCP from the headless server or running desktop app
- standalone stdio MCP for clients that still prefer a child process

Build or run it from the workspace root:

```bash
cargo run --manifest-path src-tauri/Cargo.toml --no-default-features --bin aruvi-studio-mcp
```

Or build a binary:

```bash
cargo build --manifest-path src-tauri/Cargo.toml --no-default-features --bin aruvi-studio-mcp
```

The standalone server accepts standard newline-delimited MCP JSON-RPC and the
legacy `Content-Length` framing, responding using the request's framing. Stdio
requests are limited to 16 MiB. It uses the same bootstrap path as the desktop
app, so it resolves the same app data directory, database path override file,
and `ARUVI_DB_PATH` environment variable.

### Embedded HTTP MCP

When the desktop app is running, the existing embedded Axum bridge now also serves MCP at:

```text
http://127.0.0.1:8787/api/mcp
```

The host and port come from the same bridge settings already used for the mobile companion:

- `mobile.bind_host`
- `mobile.bind_port`
- `ARUVI_WEBHOOK_HOST`
- `ARUVI_WEBHOOK_PORT`

Authentication for HTTP MCP:

- if `mcp.api_token` or `ARUVI_MCP_API_TOKEN` is set, clients must send `Authorization: Bearer <token>`
- if the bridge remains localhost-only, the token is optional for local clients
- if the bridge is exposed beyond localhost and no token is configured, MCP HTTP requests are rejected

The HTTP endpoint follows MCP streamable HTTP request semantics for `POST /api/mcp`. `GET /api/mcp` intentionally returns `405 Method Not Allowed` because Aruvi does not currently expose an SSE stream.

### Tool Groups

The MCP surface is grouped by domain instead of exposing one tool per Tauri command. Public catalog language follows the canonical model:

```text
Product -> Product Area -> Capability -> Feature -> Story -> Task
```

- `aruvi_catalog`: products, product areas, capabilities, features, product trees
- `aruvi_work_items`: story/task CRUD, hierarchy, summaries
- `aruvi_repositories`: repo registration, product/product-area attachment, workspace creation, tree/file operations, patching
- `aruvi_planner`: planner sessions, draft editing, repository analysis, plan confirmation
- `aruvi_workflows`: workflow start/advance/restart plus run and history inspection
- `aruvi_checkpoints`: approvals, artifacts, findings, logs
- `aruvi_agents`: agent registry, teams, skills, bindings, routing policies
- `aruvi_models`: providers, model definitions, local model registration, chat completion
- `aruvi_settings`: settings, mobile and MCP bridge status, database health/path controls
- `aruvi_channels`: WhatsApp, voice call, planner contact routing
- `aruvi_speech`: transcription and native speech output

Local Whisper transcription accepts WAV recordings up to 32 MiB and ten minutes.
Remote transcription follows the selected provider's input limits.

Each tool accepts:

```json
{
  "action": "domain_specific_action",
  "arguments": {
    "field_name": "value"
  }
}
```

`arguments` accepts snake_case and common camelCase aliases for the main fields.

First-class clients should prefer `catalog.product_areas.*`, `work_items.stories.create`, and `work_items.tasks.create`. Older `catalog.modules.*` and module-shaped arguments are still accepted for compatibility with existing clients and the current SQLite storage names.

### Client Setup

If Aruvi Studio is already running, prefer the embedded HTTP server. A VS Code workspace config looks like this:

```json
{
  "inputs": [
    {
      "type": "promptString",
      "id": "aruvi-mcp-token",
      "description": "Aruvi MCP bearer token",
      "password": true
    }
  ],
  "servers": {
    "aruviStudio": {
      "type": "http",
      "url": "http://127.0.0.1:8787/api/mcp",
      "headers": {
        "Authorization": "Bearer ${input:aruvi-mcp-token}"
      }
    }
  }
}
```

For clients that want stdio, point any stdio-capable MCP client at the standalone server command.

A generic stdio config looks like this:

```json
{
  "mcpServers": {
    "aruvi-studio": {
      "command": "cargo",
      "args": [
        "run",
        "--manifest-path",
        "src-tauri/Cargo.toml",
        "--no-default-features",
        "--bin",
        "aruvi-studio-mcp"
      ]
    }
  }
}
```

If your agent should target a specific database, set `ARUVI_DB_PATH` in the server environment.

On macOS and Linux, cooperating Studio processes running as the same OS user
and sharing a SQLite database use private per-session advisory lock files in `.<database filename>.planner-locks`
beside the database. The database directory must be writable, and the filesystem
must support advisory locks. All processes sharing that database must run a
version that uses these locks; older versions and direct database writers do not
participate. Do not remove the lock directory while any Studio process is running.
Windows currently has only per-service planner locking.

### Intentional Omissions

The MCP server is headless-first. Desktop-only affordances that require native dialogs or Tauri event streaming are not exposed as MCP tools:

- repository folder picker
- Finder reveal
- local model file picker
- Tauri chat stream event channel

For agent use, the non-streaming equivalents and direct path-based operations are exposed instead.

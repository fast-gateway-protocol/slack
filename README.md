# FGP Slack Daemon

[![CI](https://github.com/fast-gateway-protocol/slack/actions/workflows/ci.yml/badge.svg)](https://github.com/fast-gateway-protocol/slack/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

Fast Slack daemon for the Fast Gateway Protocol. Access channels, messages, users, and search with sub-100ms latency.

## Why?

MCP stdio tools spawn a new process for every call (~2.3s overhead). FGP Slack keeps connections warm and ready:

| Operation | FGP Slack | MCP Estimate | Improvement |
|-----------|-----------|--------------|-------------|
| List channels | ~50ms | 2.3s+ | **46x faster** |
| Send message | ~80ms | 2.4s+ | **30x faster** |
| Search | ~100ms | 2.5s+ | **25x faster** |

## Installation

```bash
# Via Homebrew (coming soon)
brew tap fast-gateway-protocol/fgp
brew install fgp-slack

# From source
git clone https://github.com/fast-gateway-protocol/slack.git
cd slack && cargo build --release
```

## Quick Start

```bash
# Set your Slack token
export SLACK_TOKEN="xoxb-your-bot-token"

# Start the daemon
fgp-slack start

# Or in foreground for debugging
fgp-slack start -f

# Check status
fgp-slack status
```

## Authentication

The daemon supports Slack Bot tokens (`xoxb-*`) or User tokens (`xoxp-*`).

**Option 1: Environment variable**
```bash
export SLACK_TOKEN="xoxb-your-token"
```

**Option 2: Command line**
```bash
fgp-slack start --token "xoxb-your-token"
```

### Required Scopes

For bot tokens, ensure your Slack app has these scopes:

- `channels:read` - List public channels
- `channels:history` - Read channel messages
- `chat:write` - Send messages
- `users:read` - List users
- `search:read` - Search messages (requires user token)
- `reactions:read` / `reactions:write` - Manage reactions

## Available Methods

### Conversations (Channels)

| Method | Description | Key Params |
|--------|-------------|------------|
| `slack.conversations_list` | List channels | `types`, `limit` |
| `slack.conversations_info` | Get channel info | `channel` (required) |
| `slack.conversations_history` | Get messages | `channel` (required), `limit` |
| `slack.conversations_members` | Get members | `channel` (required) |

### Chat (Messages)

| Method | Description | Key Params |
|--------|-------------|------------|
| `slack.post_message` | Send message | `channel`, `text` (required) |
| `slack.update_message` | Edit message | `channel`, `ts`, `text` (required) |
| `slack.delete_message` | Delete message | `channel`, `ts` (required) |

### Users

| Method | Description | Key Params |
|--------|-------------|------------|
| `slack.users_list` | List users | `limit`, `cursor` |
| `slack.users_info` | Get user info | `user` (required) |

### Reactions

| Method | Description | Key Params |
|--------|-------------|------------|
| `slack.reactions_add` | Add reaction | `channel`, `timestamp`, `name` |
| `slack.reactions_remove` | Remove reaction | `channel`, `timestamp`, `name` |
| `slack.reactions_get` | Get reactions | `channel`, `timestamp` |

### Search

| Method | Description | Key Params |
|--------|-------------|------------|
| `slack.search_messages` | Search messages | `query` (required), `count` |
| `slack.search_files` | Search files | `query` (required), `count` |

### Files

| Method | Description | Key Params |
|--------|-------------|------------|
| `slack.files_list` | List files | `channel`, `user`, `count` |

## Usage Examples

### Via FGP CLI

```bash
# List channels
fgp call slack channels

# Get messages from a channel
fgp call slack history '{"channel": "C01234567"}'

# Send a message
fgp call slack send '{"channel": "C01234567", "text": "Hello from FGP!"}'

# Search messages
fgp call slack search '{"query": "project update"}'
```

### Via UNIX Socket

```bash
# Direct socket communication
echo '{"id":"1","v":1,"method":"slack.conversations_list","params":{}}' | \
  nc -U ~/.fgp/services/slack/daemon.sock
```

## FGP Protocol

The daemon listens on `~/.fgp/services/slack/daemon.sock`.

**Request:**
```json
{"id": "uuid", "v": 1, "method": "slack.post_message", "params": {"channel": "C01234567", "text": "Hello!"}}
```

**Response:**
```json
{"id": "uuid", "ok": true, "result": {"channel": "C01234567", "ts": "1234567890.123456"}, "meta": {"server_ms": 45.2}}
```

## Daemon Management

```bash
# Start daemon (background)
fgp-slack start

# Start in foreground (for debugging)
fgp-slack start -f

# Check status
fgp-slack status

# Stop daemon
fgp-slack stop

# Health check
fgp-slack health
```

## Development

```bash
# Build debug
cargo build

# Build release
cargo build --release

# Run tests
cargo test

# Run with debug logging
RUST_LOG=debug fgp-slack start -f
```

## License

MIT

## Related

- [FGP Documentation](https://fast-gateway-protocol.github.io/fgp/)
- [daemon](https://github.com/fast-gateway-protocol/daemon) - Core FGP SDK
- [Slack API Docs](https://api.slack.com/methods)

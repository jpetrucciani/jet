# jetmux Companions: Web, MCP, Notify & Rec

`jetmux` ships four companion binaries alongside the daemon, all talking over the same local daemon socket and sharing `config.toml`.

## `jetmux-web` — Browser & Phone Client

`jetmux-web` serves an embedded web UI on localhost (`127.0.0.1:7681` by default) designed to be published over Tailscale with automatic HTTPS and identity headers:

```sh
jetmux-web &
tailscale serve --bg 7681
```

Configure roles, mobile keybars, and one-tap actions in `config.toml`:

```toml
[web]
listen = "127.0.0.1:7681"
url = "https://jetmux.your-tailnet.ts.net" # base URL for share links
# local = "owner" # optional role for localhost requests without tailnet headers
keybar = [["Esc", "Tab", "C-c", "|", "~"]]
actions = [{ name = "git status", send = "git status\r" }]

[web.users]
"you@github" = "owner" # full control
"*" = "viewer"         # read-only for everyone else on the tailnet
```

Roles: `owner` (everything), `pair` (type & interact), `viewer` (read-only). Generate a temporary read-only share link for one session:

```sh
jetmux-web share main --ttl 3600
```

## `jetmux-mcp` — MCP Server for Agents

`jetmux-mcp` exposes `jetmux` over stdio MCP (`2025-06-18`, `2025-03-26`, `2024-11-05`) so AI coding agents can create panes, run commands to completion with exit status and output, inspect interactive TUIs, and wait on patterns or events.

Scope an agent to specific sessions with repeatable `--allow` flags:

```json
{
  "mcpServers": {
    "jetmux": {
      "command": "jetmux-mcp",
      "args": ["--allow", "agent"]
    }
  }
}
```

### Exposed MCP Tools

| Tool | Purpose |
| --- | --- |
| `list_sessions` / `list_panes` | Discover sessions and panes (ids, titles, cwds, commands) |
| `create_session` / `split_pane` / `close_pane` | Manage agent workspaces |
| `run_command` | Type a command at a prompt and wait for exit status + output (uses OSC 133 blocks via `jetmux shell-init`) |
| `send_keys` | Drive interactive programs with literal `text` and key names (`Enter`, `C-c`, `Up`, …) |
| `read_screen` | Read visible screen text (or full scrollback) |
| `list_blocks` / `read_block` | List recorded OSC 133 command blocks and inspect output |
| `wait_for` / `wait_event` | Block until a screen line matches a regex or a daemon event fires |

## `jetmux-notify` — Desktop, Webhook & Web Push Alerts

Follows daemon events and sends alerts for app notifications (OSC 9 / OSC 777), slow commands, and optionally terminal bells:

```toml
[notify]
long_command = 10 # seconds; 0 disables slow-command alerts
bell = false
desktop = true    # notify-send on Linux, osascript on macOS
webhook = "https://ntfy.sh/your-topic" # POSTs message body with title header
push = true       # Web Push to browsers subscribed in jetmux-web
subject = "mailto:you@example.com"
```

Run `jetmux-notify test` to send a test alert through every configured channel, then run `jetmux-notify` in the background.

## `jetmux-rec` — Asciicast Recording & Playback

Record any pane directly from the daemon's PTY byte stream into standard asciicast v2 (`.cast`) files and replay them with interactive scrubbing:

```sh
jetmux-rec record -t main:1.1 -o demo.cast --title "deploy demo"
jetmux-rec play demo.cast --speed 1.5 --idle 2
jetmux-rec cat demo.cast
```

Playback controls: `Space` pause, `Left`/`Right` seek 5s, `+`/`-` speed, `0` restart, `q` quit.

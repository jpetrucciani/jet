# CLI & Scripting (`jet-cli`)

`jet-cli` drives running `jet` windows from any shell or script over a local, same-user control channel (a named pipe `\\.\pipe\jet-<pid>` on Windows, or a `0600` Unix socket under `$XDG_RUNTIME_DIR/jet/` / `$TMPDIR` on Unix).

Inside any shell spawned by `jet`, `$JET_SOCKET` and `$JET_PANE` are already set, so commands target the current window and pane automatically. Pass `--socket ADDRESS` to target a specific window, or `--json` for raw JSON output.

## Commands

```text
usage: jet-cli [--socket ADDRESS] [--json] COMMAND [OPTIONS]
```

| Command | Description |
| --- | --- |
| `list` | List tabs and panes (ids, titles, sizes, cwd, focus, profile, child pid) |
| `spawn [--profile P] [--cwd DIR] [-- CMD...]` | Open a new tab and print its pane id |
| `split [--pane N] [--direction right\|down\|left\|up] [--ratio R] [--profile P] [--cwd DIR] [-- CMD...]` | Split a pane and print the new pane id |
| `send-text [--pane N] [--no-paste] [TEXT]` | Type `TEXT` (or stdin) into a pane; bracketed as paste unless `--no-paste` |
| `get-text [--pane N]` | Print the pane's visible screen as plain text |
| `activate [--pane N \| --tab T]` | Focus the pane or tab and raise the window (shows quake if hidden) |
| `close [--pane N \| --tab T]` | Close a pane or tab |
| `set-title [--tab T \| --pane N] [TITLE]` | Pin a tab title (omit `TITLE` to unpin and resume OSC titles) |
| `set-icon [--tab T \| --pane N] [ICON]` | Override a tab's icon (text, `.svg` path, or `<svg...>`; omit to reset) |
| `set-color [--tab T \| --pane N] [COLOR]` | Override a tab's color (`#rrggbb`; omit to restore config color) |
| `set-var [--pane N] NAME [VALUE]` | Set a `{var.NAME}` status variable (omit `VALUE` to unset) |
| `resize [--pane N] --ratio R` | Set a pane's share of its split (`0.0`–`1.0`) |
| `reload-config` | Trigger an immediate config reload (exits nonzero on config error) |
| `events [--pane N] [--types a,b]` | Stream JSON-line events until interrupted |

## Examples

### Build a project layout

```sh
p=$(jet-cli spawn --cwd ~/src/app -- nvim)
jet-cli split --pane "$p" --direction right --ratio 0.35 -- cargo watch -x test
jet-cli split --direction down --profile pwsh
```

### Update a status segment or tab color from a script

```sh
jet-cli set-var deploy "staging 3/5"
jet-cli set-color "#d97706"

# clear when done
jet-cli set-var deploy ""
jet-cli set-color
```

### React to terminal events

Available event types: `pane-opened`, `pane-closed`, `focus`, `title`, `cwd`, `bell`, `progress`, `var`, `notification`, `command-finished`, `config-reloaded`.

```sh
jet-cli events --types bell,command-finished | while IFS= read -r ev; do
  echo "$ev"
done
```

## Wire Protocol

The control socket speaks newline-delimited JSON, so Python, PowerShell, or `socat` can talk to `jet` directly without `jet-cli`:

```json
{"id": 1, "cmd": "split", "pane": 3, "direction": "right", "profile": "pwsh"}
{"id": 1, "ok": {"pane": 7, "tab": 2}}
```

Send `{"cmd": "hello"}` to query protocol version, PID, and whether the window is a quake window.

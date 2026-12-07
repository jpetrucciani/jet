# jetmux Overview & Native Tabs

`jetmux` is a tmux-style terminal multiplexer daemon built on the same `libghostty-vt` engine as `jet`. Shells live inside the `jetmux` daemon on your server or workstation, so sessions survive network drops, client restarts, and even daemon upgrades.

## Native Tabs inside `jet`

Unlike tmux—where tabs and splits are drawn as text inside a single terminal window—`jet` understands `jetmux` natively. Define a profile pointing at a local or remote `jetmux` session:

```toml
[profiles.dev]
jetmux = { host = "voyager", session = "main", up = "dev" }
# Optional:
# program = "~/bin/jetmux" # if jetmux isn't on ssh's default PATH
# icon = "🚀"
```

When you open the `dev` profile in `jet`:

- `jet` runs `ssh -T voyager jetmux proxy -s main --up dev` (or talks directly to the local daemon when `host` is omitted on Linux/macOS).
- Every tab and split in the remote `jetmux` session appears as **native `jet` tabs and splits**, rendered locally on your GPU in your font and theme.
- Status variables (`{var.NAME}`), titles, and working directories sync right away.
- Opening the profile again adds a new tab to that session.
- **Detach vs close:** closing a tab or split closes it on the host; **Detach** (`ctrl+shift+alt+d` / `cmd+shift+alt+d` or via the palette) leaves the session running on the host and removes its tabs from `jet`. Quitting `jet` also leaves remote sessions running.

## Terminal Client (`jetmux attach`)

From any other terminal (or over plain SSH), attach directly with `jetmux`:

```sh
jetmux                          # attach to most recent session (or start one)
jetmux attach -t work           # attach to a named session
jetmux new -s work -c ~/src     # create and attach
jetmux new -d -s bg -- ./run    # start detached
jetmux ls                       # list sessions
jetmux kill -t work             # kill a session
```

### Default Keys (`jetmux attach`)

Default prefix is `C-b` (configurable via `prefix = "C-a"` or `prefix = "none"`):

| Keys | Action |
| --- | --- |
| `C-b d` | Detach |
| `C-b c` | New tab |
| `C-b n` / `N`, `C-b 1`..`9` | Next / previous tab, go to tab |
| `C-b %` or `\|`, `C-b "` or `-` | Split right / split down |
| `C-b h j k l` (or arrows) | Focus pane |
| `C-b H J K L` | Resize pane |
| `C-b x` / `C-b &` | Close pane / close tab |
| `C-b z` / `C-b o` / `C-b { }` | Zoom pane / next pane / rotate panes |
| `C-b ,` | Rename tab |
| `C-b [` / `C-b ]` | Copy mode / paste |
| `C-b p` / `C-b t` / `C-b :` | Pane mode / tab mode / command palette |
| `M-h/j/k/l`, `M-1..9` | Focus pane / go to tab (no prefix needed) |

In **copy mode** (`C-b [`): vi motions, `v` / `V` / `C-v` select, `y` yank, `/` `?` `n` `N` search, `{` `}` previous/next prompt, `F` last failed command, `Y` copy a command's output, `q` quit.

## Shared Configuration

`jetmux` reads `jet`'s config file first (its `[jetmux]` table plus shared `[theme]`, `[colors]`, and `[[status.segments]]`), and then layers `~/.config/jetmux/config.toml` (or `$JETMUX_CONFIG` / `$XDG_CONFIG_HOME/jetmux/config.toml`) on top.

This lets you keep everything in one `jet` config file, keep a standalone `jetmux` config on headless servers, or split between the two. All client, daemon, `jetmux-web`, and `jetmux-notify` processes hot-reload config edits automatically. See [Full jetmux.toml Reference](/reference-jetmux).

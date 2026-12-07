# Profiles, Persistence, Roaming & Scripting

## Session Profiles (`jetmux up`)

Declare reusable multi-tab, multi-pane layouts in `config.toml` and bring them up (or reattach if already running) with `jetmux up dev`:

```toml
[profile.dev]
cwd = "~/src/app"
env = { RUST_LOG = "info" }
# Optional mobile/web keybar rows & one-tap snippets for this session
keybar = [["C-c", "C-d", "Up", "Enter"]]
actions = [{ name = "test", send = "cargo test\r" }]

[[profile.dev.tab]]
name = "edit"
cmd = "nvim"

[[profile.dev.tab]]
name = "run"
split = "vertical" # panes side by side; "horizontal" stacks them
panes = [
  { cmd = "cargo watch -x test", weight = 2 },
  { split = "horizontal", panes = [{}, { cwd = "crates" }] }, # {} = default shell
]
```

Capture any running session as a TOML profile template with:

```sh
jetmux layout save -t main -n dev
```

## Zero-Downtime Upgrades & Reboot Persistence

### Hot Daemon Upgrade (`jetmux upgrade`)

After installing a newer `jetmux` binary on a server, run:

```sh
jetmux upgrade
```

The running daemon hands off live PTY file descriptors and session state and execs the new binary in place—no running shells, editors, or builds are interrupted, and attached clients reconnect automatically.

### Snapshots & Restore (`jetmux snapshot` / `restore`)

Survive full machine reboots by enabling periodic snapshots:

```toml
[persist]
interval = 300 # seconds (also saved on SIGTERM and via `jetmux snapshot`)
rerun = ["htop", "btop", "top", "watch", "tail -f", "journalctl -f"]
```

After reboot, run `jetmux restore`. Each saved pane returns in its original working directory with its previous scrollback restored. Safe commands listed in `rerun` (or declared in a `[profile.*]`) restart automatically; everything else is pre-typed at the prompt without executing so you can review before hitting Enter.

## UDP Roaming (`jetmux remote`)

`jetmux remote` provides a mosh-style encrypted UDP transport that survives laptop sleep, Wi-Fi/cellular switches, and packet loss—with adaptive local predictive echo on high-latency links:

```sh
jetmux remote user@box -t main
jetmux remote user@box --predict adaptive # adaptive | always | never
jetmux remote user@box --ssh 'ssh -p 2222' --server-command ~/bin/jetmux
```

**Requirements:**
- `jetmux` installed on the remote host
- SSH access for initial key exchange (`jetmux remote-serve`)
- UDP ports **`60001–61000`** reachable directly on the remote host (UDP does not tunnel through SSH jump hosts)

## Event Hooks (`[on]`)

Run shell commands in response to daemon events:

```toml
[on]
block_done = 'test "$JETMUX_EVENT_EXIT" = 0 || echo "$JETMUX_EVENT_COMMAND failed" >> ~/failures.log'
# Available hooks: session_created, session_exited, pane_exited, bell, title_changed, block_done, notify
```

Hook processes receive `JETMUX_EVENT`, `JETMUX_EVENT_SESSION`, `JETMUX_EVENT_PANE`, `JETMUX_EVENT_JSON`, plus event-specific vars (`JETMUX_EVENT_TITLE`, `JETMUX_EVENT_BODY`, `JETMUX_EVENT_COMMAND`, `JETMUX_EVENT_EXIT`, `JETMUX_EVENT_DURATION_MS`).

## Scripting CLI & Command Blocks

Target any session, tab, or pane with `-t`: `session`, `session:tab` (1-based index or tab name), `session:tab.pane`, or `session:%id`. Inside `jetmux`, `-t` defaults to the current pane. Pass `--json` for structured output.

```sh
# Tabs & panes
jetmux tab new -t main -n logs -c /var/log -- tail -f syslog
jetmux pane split -t main:1 right -- htop
jetmux pane send-keys -t main:1.2 "echo hello" Enter
jetmux pane capture -t main:1.2 -S                # screen + scrollback

# Wait for output or command completion
jetmux wait -t main:1.2 --timeout 60 "listening on"
jetmux wait -t main:1.2 --block-done

# Command blocks (enable shell integration in bash/zsh; fish works out of the box)
eval "$(jetmux shell-init bash)" # or zsh
jetmux pane blocks -t main:1.1
jetmux pane read-block -t main:1.1

# Raw event stream & socket RPC
jetmux events -t main
jetmux rpc list_sessions
```

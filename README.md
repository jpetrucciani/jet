<p align="center"><img src="crates/jet/assets/jet.svg" width="140" alt="jet"></p>

<h1 align="center">jet</h1>

<p align="center">
  A fast, native GPU terminal for Windows, macOS and Linux, and <strong>jetmux</strong>, a multiplexer whose sessions jet shows as its own tabs and splits. Built in Rust on <a href="https://ghostty.org">libghostty-vt</a>.
</p>

<p align="center">
  <a href="https://jet.gemologic.dev">Docs</a> ·
  <a href="https://github.com/jpetrucciani/jet/releases/latest">Releases</a> ·
  <a href="#install">Install</a> ·
  <a href="#configure">Configure</a> ·
  <a href="#jetmux">jetmux</a> ·
  <a href="#jet-for-ios">iOS</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

<table>
  <tr>
    <td><img src="docs/screenshots/windows.png" alt="jet on Windows"></td>
    <td><img src="docs/screenshots/macos.png" alt="jet on macOS"></td>
  </tr>
  <tr>
    <td align="center"><sub>Windows (custom title bar, status segments, splits)</sub></td>
    <td align="center"><sub>macOS (native traffic lights, custom bar, splits)</sub></td>
  </tr>
</table>

## jet

- **Ghostty's emulation:** parsing, scrollback, reflow, the Kitty keyboard protocol and mouse reporting come from `libghostty-vt`. Images with the Kitty graphics protocol.
- **GPU rendering** with `wgpu` (DirectX 12, Metal, Vulkan): ligatures, color emoji, fallback fonts. Ghostty's ~900 themes built in, previewed live from the palette, with a light and a dark one following the system.
- **Tabs, splits and profiles** (named shells, or `ssh` straight into a box), with zoom, resize and a **command palette** for every action. Right-click the tab bar for a profile menu; separate default profiles for new windows, quake and new tabs. A profile can have its own theme and a tab color (the whole tab, an edge line, a dot or the title), and so can a host: `ssh` into `prod-*` and the pane turns red. Any tab can be colored from the palette.
- **Safe by default:** asks before closing a tab or window with something running, and before pasting lines a prompt would run (not into programs with bracketed paste).
- **Search** (text or regex) over screen and history, **copy mode** with vi keys, and **quick select** for URLs, paths and hashes, or (`Tab` in the find bar) whatever a search matched.
- **Shell integration** for bash, zsh and PowerShell, set up without touching your dotfiles: directory reports (OSC 7), prompt marks (OSC 133) for jump-to-prompt, copying the last output and showing its exit status (`{exit}`).
- **Status segments** in the title bar, tab bar or a row: `{user}@{host}`, `{dir}`/`{cwd}`, the running program, progress, exit status, git or k8s context from a script (`{var.NAME}`). They follow `ssh` and `sudo`. See [docs/status.md](docs/status.md).
- **Plumbing:** Ctrl+click text a regex matches (it underlines while Ctrl is held) to open a URL, run a program, or open a split on the box the pane is ssh'd into. `file:line` to your editor, hashes to `git show`.
- **Follow ssh:** a new tab from a pane running `ssh` (or `wsl.exe`) lands on the same host in the same directory.
- **Quake window:** a global hotkey (`ctrl+space`, `ctrl+grave` on macOS) drops a window from any edge or fraction of the screen. Drag it by the tab bar or size it from an edge (or lock it with `movable = false` / `resizable = false`). On Windows it starts at sign-in by default, with its own profile and tray icon, optionally over the taskbar, and works over games that turn hotkeys off (`hotkey-hook`). There can be several (`[quake.NAME]`, on Windows), each with its own place, profile and hotkeys: ones sharing a hotkey drop together, like a terminal on each side of the screen.
- **Bell and notification sounds:** a wav, mp3, ogg or flac for the bell and another for notifications, per profile too, so an agent (Claude Code, Codex) ringing for you can sound like itself.
- **Session restore**, desktop **notifications** (OSC 9/777/99), taskbar **progress** (OSC 9;4), **clipboard writes** (OSC 52, never reads), hyperlinks (OSC 8).
- **Window styling:** jet's own title bar with the tabs in it, opacity, and on Windows Mica/Acrylic, corners and border colors.
- **`jet-cli`** drives running windows from scripts: open tabs and splits, send and read text, set titles/colors/status variables, stream events.
- **Ghostty config passthrough:** an existing Ghostty config, its themes and `keybind` lines work as they are.

## jetmux

A tmux-style daemon that owns the shells, so sessions outlive any client.

- **Shown by jet as native tabs:** a profile with `jetmux = { host = ... }` runs `ssh host jetmux proxy` and turns the session's tabs and splits into jet's, drawn by jet in your theme. Closing a tab closes it on the host; `detach` (palette or a keybind) leaves the session running. Quitting jet leaves it running too.
- **A terminal client** (`jetmux attach`) for any other terminal, with a prefix key (`C-b`), a status bar sharing jet's segments, copy mode and a palette.
- **Survives restarts:** `jetmux upgrade` replaces the daemon without losing a process; `snapshot`/`restore` bring sessions back after a reboot, shells in their old directories with the last command typed but not run.
- **Profiles:** named layouts (tabs, splits, commands, env) that `jetmux up NAME` creates or attaches to.
- **Roaming:** `jetmux remote host` is a mosh-style UDP link that survives sleep and network changes, with predictive echo on slow links.
- **Scripting:** `jetmux pane send-keys/capture/wait`, command blocks, JSON events, and a socket API.
- **Companions:** `jetmux-web` (browser and phone client, via `tailscale serve`), `jetmux-notify` (desktop, webhook and web push alerts for app notifications and slow commands), `jetmux-mcp` (an MCP server for agents, e.g. `jetmux-mcp --allow agent`), `jetmux-rec` (asciicast recording and playback).
- **One config:** jetmux reads jet's `[jetmux]`, `[theme]`, `[colors]` and `[status]`, then its own `~/.config/jetmux/config.toml` on top. See [docs/jetmux.toml](docs/jetmux.toml).

## jet for iOS

A companion native SSH and `jetmux` roaming client for iPhone and iPad, powered by `jet`'s open-source `libghostty-vt` engine and GPU renderer: Ed25519 and Secure Enclave keys, Face ID / app lock, jump hosts, port & agent forwarding, Files app SFTP extension, Lock Screen & Dynamic Island Live Activities, Shortcuts actions, and UDP roaming with `jetmux`. See [docs/ios.md](docs/ios.md).

## Install

Download prebuilt binaries from the [latest GitHub Release](https://github.com/jpetrucciani/jet/releases/latest):

|             |                                                                                                                                                                                                                                                                                                                                                              |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **Windows** | The `.msi` (per-user, no admin: Start Menu, PATH, "Open jet here" in Explorer, upgrades in place), or Scoop: `scoop install https://github.com/jpetrucciani/jet/releases/latest/download/jet.json`, then `scoop update jet`. Or unzip anywhere, keeping `conpty.dll` and `OpenConsole.exe` beside `jet.exe` (a newer ConPTY than Windows ships). |
| **macOS**   | Move `jet.app` from the Apple Silicon `.zip` to `/Applications`. Not notarized yet: allow it under Privacy & Security, or run `xattr -dr com.apple.quarantine /Applications/jet.app`.                                                                                                                                                                     |
| **Linux**   | Put `jet` and `jet-cli` from the `.tar.gz` on `PATH`. Needs Vulkan (or GL) and Wayland or X11, glibc 2.35+.                                                                                                                                                                                                                                                |
| **jetmux**  | Static tarballs for any x86_64 or aarch64 Linux, and Apple Silicon macOS: untar onto `PATH` on each server.                                                                                                                                                                                                                                                 |
| **Nix**     | `default.nix` exports `jetmux`, `jetmux-static` and `homeManagerModules.default` (`programs.jet` config, `programs.jetmux` package/config + systemd user service).                                                                                                                                                                                          |

```nix
# Nix / Home Manager example (pin a commit rev in practice)
let
  jet = import (fetchTarball "https://github.com/jpetrucciani/jet/archive/main.tar.gz") { };
in {
  imports = [ jet.homeManagerModules.default ];
  programs.jet.enable = true;
  programs.jetmux = { enable = true; service = true; };
}
```

`jet`'s x86_64 builds need AVX2 (`x86-64-v3`: Intel Haswell, AMD Zen or newer). `jetmux`'s run on any x86_64 or aarch64.

## Configure

`jet` reads the first of `$JET_CONFIG`, `~/.jet/config.toml`, then `%APPDATA%\jet\config.toml` (Windows) or `~/.config/jet/config.toml` (macOS/Linux). Every key with its default is in [docs/config.toml](docs/config.toml). Changes apply on save; `jet config check` shows what was read and what's wrong. In the palette (`ctrl+shift+p` / `cmd+shift+p`), **Open config** opens it (creating a commented starter config if missing), and **Choose theme** previews themes live and writes the one you pick.

`jet [DIR] [--profile NAME] [-e COMMAND ARGS...]` opens a window there or running that; `jet quake [NAME]` toggles the drop-down window (or one of them).

```toml
include = ["local.toml"] # per-machine overrides; fine if missing

[font]
family = "JetBrains Mono"
size = 13

[theme]
name = "Dracula+ High Contrast" # any Ghostty theme
# light = "Nu Disco Light"      # or follow system light/dark mode
# dark = "Nu Disco Dark"

[window]
decorations = "custom" # jet's title bar, tabs in it

[shell] # Windows default: pwsh, else powershell
command = ["C:/Program Files/Git/bin/bash.exe", "-l"]
# profile = "bash"                  # new tabs and splits; [window] profile
# and [quake] profile for first tabs

[profiles.voyager]
command = "ssh voyager"

[profiles.dev] # a jetmux session as jet tabs
jetmux = { host = "voyager", session = "main", up = "dev" }

[[status.segments]]
text = "{user}@{host}"
[[status.segments]]
text = "{dir}"

[quake]
x = 0.0
width = 0.3 # the left 30%, full height
height = 1.0

[plumb.code] # Ctrl+click file:line
match = '(?<file>[\w./-]+\.\w+):(?<line>\d+)'
run = ["code", "--goto", "{file}:{line}"]

[keybinds]
"ctrl+alt+v" = "new_tab:voyager"
"ctrl+alt+m" = "new_tab:dev"
"ctrl+enter" = 'text:\r'
```

### Default keys

All actions and defaults are documented in [docs/config.toml](docs/config.toml):

| Action                                  | Windows / Linux                                    | macOS                                        |
| --------------------------------------- | -------------------------------------------------- | -------------------------------------------- |
| copy / paste                            | `ctrl+shift+c` / `v`                               | `cmd+c` / `cmd+v`                            |
| new tab, close split or tab             | `ctrl+t`, `ctrl+shift+w`                           | `cmd+t`, `cmd+w`                             |
| next tab, go to tab                     | `ctrl+tab`, `alt+1..9`                             | `ctrl+tab`, `cmd+1..9`                       |
| split right / down                      | `ctrl+shift+o` / `e`                               | `cmd+d` / `cmd+shift+d`                      |
| move between / resize splits            | `ctrl+alt+arrows`, `ctrl+shift+alt+arrows`         | `cmd+alt+arrows`, `cmd+ctrl+arrows`          |
| zoom split                              | `ctrl+shift+enter`                                 | `cmd+shift+enter`                            |
| search, copy mode, quick select         | `ctrl+shift+f`, `ctrl+shift+x`, `ctrl+shift+space` | `cmd+f`, `cmd+shift+x`, `cmd+shift+space`    |
| command palette                         | `ctrl+shift+p`                                     | `cmd+shift+p`                                |
| previous / next prompt                  | `ctrl+shift+page_up` / `down`                      | `cmd+up` / `cmd+down`                        |
| font size                               | `ctrl+=`, `ctrl+-`, `ctrl+0`                       | `cmd+=`, `cmd+-`, `cmd+0`                    |
| detach the jetmux session in front      | `ctrl+shift+alt+d`                                 | `cmd+shift+alt+d`                            |
| new tab from a profile (`new_tab_menu`) | right-click the tab bar                            | right-click the tab bar                      |

## Docs

- Full documentation site: [jet.gemologic.dev](https://jet.gemologic.dev) (source in [docs/](docs/))
- Config references (test-verified): [docs/config.toml](docs/config.toml) and [docs/jetmux.toml](docs/jetmux.toml)
- Status bar & zero-fork bash hook: [docs/status.md](docs/status.md) and [docs/jet-status.bash](docs/jet-status.bash)
- iOS companion app: [docs/ios.md](docs/ios.md)
- Release history: [CHANGELOG.md](CHANGELOG.md)

## Build

Everything builds in the Nix dev shell (`nix-shell` or `direnv`), with pinned Rust, Zig 0.15 and `libghostty`. Windows binaries cross-compile from Linux. `cargo run -p jet` and `cargo run -p jetmux` work natively.

| Command                         | Does                                                                                     |
| ------------------------------- | ---------------------------------------------------------------------------------------- |
| `check`                         | fmt, clippy, tests, lavapipe goldens, and license checks (CI on Linux and macOS)         |
| `check_win`                     | cross-build and clippy the Windows build (CI)                                            |
| `check_web`                     | verify `jetmux-web` TS bindings match Rust, typecheck, and build (CI)                    |
| `build_win`                     | cross-compile every Windows-compatible binary (`x86_64-pc-windows-msvc`)                 |
| `bundle_mac`                    | build `target/release/jet.app` on macOS                                                  |
| `jetmux_ts`, `jetmux_web_build` | regenerate the web UI's TypeScript types, build the embedded UI                          |
| `pnpm --dir docs dev` / `build` | serve or build the VitePress docs site in `docs/`                                        |

Release, PGO, Windows devhost, and benchmark scripts (`dist_*`, `pgo*`, `win_manifests`, `update_themes`, `deploy`/`smoke_win`/`shot`, `jetmux_perf`) are defined in [default.nix](default.nix) and documented in [AGENTS.md](AGENTS.md).

Releases: bumping `[workspace.package] version` in `Cargo.toml` on `main` builds every archive and publishes `v<version>`, with notes extracted from the matching section of [CHANGELOG.md](CHANGELOG.md).

## License

[MIT](LICENSE)

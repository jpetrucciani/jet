# Configuration

`jet` reads TOML from the **first** path that exists:

1. `$JET_CONFIG`
2. `~/.jet/config.toml` (all platforms)
3. `%APPDATA%\jet\config.toml` (Windows) or `$XDG_CONFIG_HOME/jet/config.toml` / `~/.config/jet/config.toml` (Linux and macOS)

Changes hot-reload as soon as you save. If a config has an error, `jet` keeps the previous valid config active and shows an error banner in the window. Run `jet config check` to inspect the resolved files, warnings, and effective config.

Every option at its default value is listed in the [Full config.toml Reference](/reference-config).

## Layering with `include`

Share a base config across machines and layer machine-specific overrides on top:

```toml
include = ["local.toml", "~/.jet/work.toml"]
```

- Later files override earlier ones; tables like `[profiles]`, `[plumb]`, and `[hosts]` merge by name.
- Missing files are skipped quietly (listed by `jet config check`) and picked up automatically once created.
- Windows-only keys (`backdrop`, `corners`, `border-color`, etc.) are accepted and ignored on macOS/Linux so one file serves every machine.

## Fonts & Ligatures

`jet` bundles JetBrains Mono as a zero-setup default and shapes text with `harfrust` + `swash`, with OS font fallback (DirectWrite on Windows, `fontdb` on macOS/Linux) for CJK, symbols, and color emoji.

```toml
[font]
family = "JetBrains Mono"
size = 13.0
features = [] # e.g. ["-calt"] to disable ligatures, or ["ss01", "zero"]
```

## Window Chrome & Styling

```toml
[window]
decorations = "custom"        # system | custom | none
opacity = 0.95                # applies to default background only; text stays solid
backdrop = "mica"             # Windows only (with opacity < 1): none | mica | acrylic | tabbed
corners = "round"             # Windows only: default | round | small | square
titlebar-color = "background" # Windows only: background | system | #rrggbb
border-color = "system"       # Windows only: system | none | background | #rrggbb
color-scheme = "auto"         # auto | dark | light
padding = 4                   # DIPs around the terminal grid
columns = 100
rows = 30
restore = false               # reopen last window's tabs, splits and cwds on launch
confirm-close = true          # prompt before closing a tab/window with a running child
unfocused-split-opacity = 0.7 # dim inactive splits (1.0 disables dimming)
```

On macOS, `decorations = "custom"` keeps native traffic lights in `jet`'s title bar; switching `decorations` takes effect on restart.

## Tab Bar

```toml
[tab-bar]
show = "auto"        # auto (2+ tabs) | always | never
position = "top"     # top | bottom | left | right
width = 24           # cells, for left/right sidebars
color-style = "fill" # fill | top | bottom | left | right | dot | text
```

## Shell & Shell Integration

```toml
[shell]
command = ["C:/Program Files/Git/bin/bash.exe", "-l"]
follow-ssh = true   # new tab/split from an ssh or wsl pane lands on the same host & cwd
integration = true  # automatic bash (4+), zsh and PowerShell integration without touching dotfiles
# profile = "bash"  # default profile for new tabs/splits
```

When `integration = true`, `jet` injects non-invasive shell hooks for bash, zsh, and PowerShell to report working directories (OSC 7) and prompt/command marks (OSC 133)—enabling jump-to-prompt, copy-last-output, and `{exit}` status segments automatically.

## Terminal Behavior, Bells & Sounds

```toml
[terminal]
scrollback = 10000
copy-on-select = true
clipboard-write = true         # OSC 52 writes allowed; reads are never answered
notifications = true           # OSC 9 / OSC 777 / OSC 99 desktop notifications
paste-protection = true        # confirm multi-line pastes without bracketed paste
bell = ["flash", "attention"]  # flash | attention | sound
bell-sound = "~/sounds/ding.ogg"
notification-sound = "~/sounds/chime.mp3"
sound-volume = 1.0
```

Audio supports `wav`, `mp3`, `flac`, and `ogg` (Vorbis). On Linux, `jet` dlopens ALSA (`libasound`) on first playback so it still runs cleanly without ALSA installed. Individual [profiles](/profiles-and-plumbing) can override `bell-sound` and `notification-sound` (for example, distinct sounds for Claude Code or Codex tabs).

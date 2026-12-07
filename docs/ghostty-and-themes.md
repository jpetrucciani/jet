# Ghostty Migration & Themes

`jet` shares Ghostty's VT emulation (`libghostty-vt`), ships Ghostty's ~900 built-in themes, and imports an existing Ghostty config automatically so one setup works across both terminals.

## Ghostty Config Passthrough

If you already have a Ghostty config at one of its standard locations, `jet` imports it automatically:

- **Linux:** `~/.config/ghostty/config` or `~/.config/ghostty/config.ghostty`
- **macOS:** `~/Library/Application Support/com.mitchellh.ghostty/config` (or `~/.config/ghostty/config`)
- **Windows:** `%LOCALAPPDATA%\ghostty\config`

To point at a specific file or disable auto-import:

```toml
[ghostty]
config-file = "~/.config/ghostty/config" # or false to opt out
cursor-style = "bar"                     # inline Ghostty keys work too
font-feature = ["-calt"]
```

### Precedence

Settings merge from lowest to highest priority:

1. Imported Ghostty config (`ghostty.config-file`)
2. Inline `[ghostty]` keys in `jet`'s `config.toml`
3. Native `jet` TOML keys (`[font]`, `[theme]`, `[colors]`, `[window]`, `[keybinds]`, etc.)

Unsupported Ghostty keys log one warning each in `jet config check` and are ignored so a shared config never fails to load.

### Supported Ghostty Keys

- **Fonts:** `font-family`, `font-size`, `font-feature`
- **Colors & themes:** `theme` (including `light:X,dark:Y`), `palette`, `background`, `foreground`, `cursor-color`, `selection-background`, `selection-foreground`
- **Window:** `background-opacity`, `window-padding-x`, `window-padding-y`, `unfocused-split-opacity`, `confirm-close-surface`
- **Terminal & input:** `command`, `keybind` (including `keybind = clear`), `cursor-style`, `cursor-style-blink`, `copy-on-select`, `clipboard-write`, `desktop-notifications`, `clipboard-paste-protection`

## Themes

### Built-in Themes

`jet` embeds ~900 themes from iTerm2-Color-Schemes / Ghostty plus `jet`'s own themes (`Grapebox`, `Dank Neon`, `Dank Neon Light`, `Nu Disco Dark`, `Nu Disco Light`).

Press `ctrl+shift+p` (`cmd+shift+p` on macOS) and run **Choose theme** to filter and preview themes live; pressing `Enter` writes your choice to `config.toml`.

```toml
[theme]
name = "Dracula+ High Contrast"
```

### Following System Light / Dark Mode

On Windows and macOS, set `light` and `dark` to switch themes automatically when the OS changes appearance (Linux counts as dark):

```toml
[theme]
light = "Nu Disco Light"
dark = "Nu Disco Dark"
```

When **Choose theme** is used while `light`/`dark` are active, it updates whichever mode is currently in effect.

### Custom Theme Files

`theme.name` (and `light`/`dark`) also accepts:

- A file path (e.g., `"~/themes/my-theme"`)
- A filename looked up in `themes/` beside your `jet` config (`~/.jet/themes/`, `%APPDATA%\jet\themes`, `~/.config/jet/themes/`) or Ghostty's `themes/` directory

Local theme files override built-in themes of the same name. Any colors set under `[colors]` override the active theme.

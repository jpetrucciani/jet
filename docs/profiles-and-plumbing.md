# Profiles, Host Rules & Plumbing

## Profiles

Profiles define named shells, remote SSH connections, agent tabs, or `jetmux` sessions. Open them via keybinds (`new_tab:<name>`, `new_split:right:<name>`), right-clicking the tab bar (`new_tab_menu`), the command palette, or `jet --profile <name>`.

```toml
[profiles.ubuntu]
command = "wsl.exe -d Ubuntu"
icon = "🐧"
cwd = "C:/src"

[profiles.voyager]
command = "ssh voyager"
theme = "Red Alert"
colors.background = "#2a0000"
tab-color = "#cc3333"
color-style = "fill" # fill | top | bottom | left | right | dot | text

[profiles.claude]
command = "claude"
bell-sound = "~/sounds/claude.ogg"
notification-sound = "~/sounds/done.mp3"

[profiles.dev]
jetmux = { host = "voyager", session = "main", up = "dev" }
```

- **Default profiles:** set `[window] profile` for new windows, `[quake] profile` (or `[quake.NAME] profile`) for quake windows, and `[shell] profile` for new tabs and splits.
- **Icons:** accept plain text/emoji, a path to an `.svg` file (relative to `config.toml` or `~/`), or inline `<svg ...>...</svg>`.
- **Dynamic chrome:** when a profile overrides `theme` or `colors`, `jet`'s title bar and tab bar adopt its colors while focused.

## Host Rules (`[hosts]`)

Automatically change a pane's theme, colors, or tab color whenever its `{host}` (from OSC 3008, OSC 7, or the foreground `ssh` command) matches a regex. Host rules override the pane's profile; the first rule matching by name wins.

```toml
[hosts.prod]
match = '^prod-'
tab-color = "#cc3333"
theme = "Red Alert"

[hosts.staging]
match = '^staging-'
tab-color = "#d97706"
color-style = "top"
```

You can also recolor any tab manually on the fly via the command palette (**Set tab color**), a keybind (`set_tab_color`), or `jet-cli set-color`.

## Follow SSH & WSL

```toml
[shell]
follow-ssh = true
```

When enabled, opening a new tab or split from a pane running `ssh` starts another `ssh` to the same destination (with the same options) directly in the remote shell's last reported directory (OSC 7). Pair with `ControlMaster auto` in `~/.ssh/config` for instant, zero-auth new tabs. The same works for `wsl.exe`, preserving the distro, user, and working directory (`--cd`).

## Plumbing (`[plumb]`)

Inspired by Plan 9's plumber: hold `Ctrl` (`Cmd` on macOS) and hover over text matching any rule's regex to underline it, then click to run its action. When multiple rules match, the longest match wins. Plumbing rules take precedence over built-in URL opening.

Each rule takes a `match` regex, an optional scope (`on = "any" | "local" | "remote"`), and **one** action:

- `open = "URL"` — open an `http`, `https`, or `mailto` URL with the system handler.
- `run = [...]` — spawn a local program in the background.
- `view = [...]` — open a new split (`in = "right" | "down" | "left" | "up" | "tab"`) running the command *where the pane is* (locally, or over the pane's active SSH connection in its remote OSC 7 directory).

Template placeholders: `{0}` (whole match), `{name}` (named capture `(?<name>...)`), `{cwd}`, and `{host}`. Each argument is substituted independently and shell-quoted for remote commands, so screen text cannot inject shell words or commands.

```toml
[plumb.issue]
match = '#(?<n>\d+)'
open = "https://github.com/me/repo/issues/{n}"

[plumb.code]
match = '(?<file>[\w./-]+\.\w+):(?<line>\d+)'
on = "local"
run = ["code", "--goto", "{file}:{line}"] # Windows: ["cmd", "/c", "code", ...]

[plumb.code-remote]
match = '(?<file>[\w./-]+\.\w+):(?<line>\d+)'
on = "remote"
view = ["nvim", "+{line}", "{file}"]

[plumb.commit]
match = '\b[0-9a-f]{7,40}\b'
view = ["git", "show", "{0}"]
in = "down"
```

# Keybinds, Search & Copy Mode

`jet` uses Ghostty's chord and action names, so `keybind = ...` lines imported from a Ghostty config work seamlessly.

## Default Keybinds

| Action | Windows / Linux | macOS |
| --- | --- | --- |
| Copy / Paste | `ctrl+shift+c` / `ctrl+shift+v` | `cmd+c` / `cmd+v` |
| New tab | `ctrl+t`, `ctrl+shift+t` | `cmd+t` |
| Close split or tab | `ctrl+shift+w` | `cmd+w` |
| Next / Previous tab | `ctrl+tab` / `ctrl+shift+tab` | `ctrl+tab`, `cmd+shift+]` / `cmd+shift+[` |
| Go to tab 1–8 / last | `alt+1`..`alt+8` / `alt+9` | `cmd+1`..`cmd+8` / `cmd+9` |
| Split right / down | `ctrl+shift+o` / `ctrl+shift+e` | `cmd+d` / `cmd+shift+d` |
| Focus split (direction) | `ctrl+alt+arrows` | `cmd+alt+arrows` |
| Focus prev / next split | `ctrl+shift+[` / `ctrl+shift+]` | `cmd+[` / `cmd+]` |
| Resize split | `ctrl+shift+alt+arrows` | `cmd+ctrl+arrows` |
| Equalize splits | `ctrl+shift+alt+=` | `cmd+ctrl+=` |
| Zoom split | `ctrl+shift+enter` | `cmd+shift+enter` |
| Search (find bar) | `ctrl+shift+f` | `cmd+f` |
| Copy mode (vi keys) | `ctrl+shift+x` | `cmd+shift+x` |
| Quick select | `ctrl+shift+space` | `cmd+shift+space` |
| Command palette | `ctrl+shift+p` | `cmd+shift+p` |
| Previous / Next prompt | `ctrl+shift+page_up` / `page_down` | `cmd+up` / `cmd+down` |
| Font size (+ / - / reset) | `ctrl+=` / `ctrl+-` / `ctrl+0` | `cmd+=` / `cmd+-` / `cmd+0` |
| Detach `jetmux` session | `ctrl+shift+alt+d` | `cmd+shift+alt+d` |
| Profile menu | Right-click tab bar | Right-click tab bar |

## Customizing `[keybinds]`

```toml
[keybinds]
# defaults = false          # uncomment to drop all built-in bindings

"ctrl+t" = "unbind"         # hand Ctrl+T back to fzf / readline
"ctrl+shift+d" = "new_split:right"
"ctrl+alt+v" = "new_tab:voyager"
"ctrl+enter" = 'text:\r'    # send raw text (\r \n \t \e \xHH \u{HHHH})
"ctrl+alt+y" = "copy_command_output"
```

Useful actions that are unbound by default (also runnable from the command palette):

- `copy_command_output` — copy the last command's output (requires OSC 133 prompt marks)
- `rename_tab` — pin a custom tab title (empty restores the shell's title)
- `set_tab_color` / `set_tab_color:#rrggbb` / `set_tab_color:none`
- `move_tab:-1` / `move_tab:1`
- `new_tab_menu`, `open_config`, `choose_theme`, `reload_config`, `reset_quake`, `copy_version`

See [Full config.toml Reference](/reference-config) for the complete list of modifiers, key names, and actions.

## Search & Find Bar

Press `ctrl+shift+f` (`cmd+f` on macOS) to search across the focused pane's visible screen and scrollback history as you type:

- **Smart case:** case-insensitive until the query contains an uppercase letter.
- `Enter` / `Up` moves to the older match above; `Shift+Enter` / `Down` moves to the newer match below.
- `Alt+R` toggles between literal text and Rust regular expressions.
- `Tab` (or your `quick_select` binding) labels every visible match on screen—type a label to copy that match immediately and close search.
- `Escape` closes the find bar.

## Copy Mode

Press `ctrl+shift+x` (`cmd+shift+x` on macOS) to place a vi-style cursor on the focused pane:

- **Move:** `h` `j` `k` `l`, arrow keys, `w` `b` `e`, `0` `^` `$`, `g` `G`, `H` `M` `L`, `Ctrl+U`/`D`, `Ctrl+B`/`F`, `PageUp`/`PageDown`
- **Select:** `v` (character), `V` (line), `Ctrl+V` (block), `o` (swap selection ends)
- **Copy & exit:** `y` or `Enter` copies to clipboard and exits; `Escape` or `q` exits without copying.

## Quick Select

Press `ctrl+shift+space` (`cmd+shift+space` on macOS) to label URLs, file paths, git hashes, and IP addresses visible in the pane:

- Type a label in **lowercase** to copy it to the clipboard.
- Type a label in **UPPERCASE** to copy it *and* paste it into the pane.
- Press `Escape` to cancel.

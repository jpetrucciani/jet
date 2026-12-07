# Terminal Protocols & OSC Support

`jet` delegates core VT parsing, scrollback, reflow, mouse reporting, and the Kitty keyboard protocol to `libghostty-vt`, and layers host-side protocol handling on top:

## OSC Sequences

| Sequence | Support |
| --- | --- |
| **OSC 0 / OSC 2** | Window and tab title updates (also exposed as `{title}` and `title` CLI events) |
| **OSC 7** | Working directory & remote host reporting (`file://host/path`), feeding `{cwd}`, `{dir}`, `{host}`, new-tab cwd, `follow-ssh`, and remote plumbing |
| **OSC 8** | Explicit hyperlinks (`http`, `https`, and `mailto` only—`file://` is intentionally ignored for safety) |
| **OSC 9 / OSC 777 / OSC 99** | Desktop notifications (suppressed for the focused pane; `OSC 99` respects Kitty's `o=` flag), optional `notification-sound`, and `notification` CLI events |
| **OSC 9;4** | Progress reporting: Windows taskbar progress bar and `{progress}` status field |
| **OSC 9;9** | ConEmu / PowerShell working directory reporting |
| **OSC 52** (and iTerm2 **OSC 1337 Copy**) | Clipboard writes (enabled via `[terminal] clipboard-write = true`). Clipboard **reads (`?`) are never answered** |
| **OSC 133** | Shell prompt and command marks (`A`/`B`/`C`/`D`): powers `jump_to_prompt`, `copy_command_output`, `{exit}` status field, `command-finished` CLI events, and `jetmux` command blocks |
| **OSC 1337 SetUserVar** | Per-pane user variables (`{var.NAME}`), compatible with WezTerm and iTerm2 prompt scripts |
| **OSC 3008** | Innermost execution context (`sudo`, `run0`, containers, VMs, remote hosts), feeding `{user}`, `{host}`, and `{context}` |

## CSI Queries, Graphics & Sync

- **XTVERSION (`CSI > q`):** Responds with `jet <version>` for Neovim, tmux, and TUI feature detection.
- **XTWINOPS (`CSI 14/16/18 t`):** Reports grid and cell dimensions in pixels for image tools.
- **Color scheme query (`CSI ? 996 n`):** Reports dark or light based on the active background luminance.
- **Synchronized output (DEC mode 2026):** Holds the previous frame while active to prevent flicker during full-screen redraws, with a 1-second safety timeout so a crashed app cannot freeze the pane.
- **Kitty graphics protocol:** Decodes PNG images into GPU textures clipped to the pane, supporting negative `z` (under text) and positive `z` (over text), with a 320 MB per-pane image budget.
- **Kitty keyboard protocol:** Full progressive enhancement via `libghostty-vt`'s key encoder.

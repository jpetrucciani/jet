# Quake Mode

`jet quake` runs a drop-down terminal toggled by a global hotkey (or by invoking `jet quake` again), anchored to any fraction of a monitor.

```toml
[quake]
hotkey = "ctrl+space" # macOS default: "ctrl+grave"
monitor = "cursor"    # cursor | primary
x = 0.0               # fractions of monitor work area
y = 0.0
width = 1.0
height = 0.45
hide-on-blur = true
always-on-top = true
taskbar = false
movable = true        # drag by the tab bar; false locks position
resizable = true      # Windows & Linux: drag edges; false locks size
autostart = true      # Windows & macOS: start at sign-in
# profile = "bash"
```

Drag the quake window by its tab bar or resize it from an edge to adjust it temporarily for the session; run **Quake: reset position** (`reset_quake`) from the command palette to snap it back to `[quake]`. Set `movable = false` and/or `resizable = false` to lock it in place.

## Multiple Quake Windows (Windows)

Define named `[quake.NAME]` tables on Windows to run multiple independent quake windows—each inherits defaults from `[quake]` (except `autostart` and `hotkey-hook`, which apply globally):

```toml
[quake]
hotkey-hook = true # catch hotkeys even inside games that block them
over-taskbar = false

[quake.left]
x = 0.0
width = 0.3
height = 1.0
profile = "work"

[quake.right]
x = 0.7
width = 0.3
height = 1.0
hotkey = ["ctrl+space", "ctrl+alt+r"]
```

- Windows that **share a hotkey** (like `ctrl+space` above) drop and hide together, focusing the one last used.
- Give a window a list of hotkeys so it participates in a shared chord *and* has its own dedicated chord.
- Toggle a specific window from a script or shortcut with `jet quake NAME`.
- On Windows, a lightweight `jet quake` coordinator holds the hotkeys and a single system tray icon listing all quake windows.

## Platform Notes

### Windows

- **Autostart & tray:** Enabled by default (`autostart = true`). Click the tray icon to toggle; right-click to toggle a specific quake window or quit. Upgrading via the MSI automatically restarts quake.
- **Games (`hotkey-hook = true`):** Installs a low-level keyboard hook so the quake chord still fires over games that disable standard global hotkeys (e.g., League of Legends). Note: does not intercept keys while an elevated (Administrator) window is focused.
- **`over-taskbar = true`:** Computes `x`/`y`/`width`/`height` against the full monitor rect instead of the work area, allowing the quake window to cover the taskbar.
- **Ctrl+Space & CJK IME:** `ctrl+space` conflicts with Windows' CJK IME toggle; switch to `"super+grave"` if you use an IME.

### macOS

- Default hotkey is `ctrl+grave` (`Ctrl+\``) since macOS uses `Ctrl+Space` for input source switching.
- Registers via Carbon (`RegisterEventHotKey`), requiring no Accessibility permission.
- `autostart = true` installs a LaunchAgent at `~/Library/LaunchAgents/dev.jet.quake.plist`.
- Runs as an accessory app (no Dock icon) unless `taskbar = true` (read at startup), in which case clicking the Dock icon also toggles it.

### Linux

- Linux has no built-in global hotkey registration here: bind `jet quake` in your desktop environment or window manager shortcuts. Re-running `jet quake` toggles the running instance over its CLI socket.
- Runs on X11 or XWayland (Wayland does not allow self-positioning or hiding windows natively). `taskbar` is ignored.

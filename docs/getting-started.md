# Getting Started

Prebuilt binaries for Windows, macOS, Linux, and `jetmux` are published on the [GitHub Releases page](https://github.com/jpetrucciani/jet/releases/latest).

## Install

### Windows

- **MSI installer (recommended):** Per-user install with no admin prompt. Adds Start Menu shortcuts, `PATH` (`jet` and `jet-cli`), an **"Open jet here"** Explorer context menu entry, and upgrades cleanly in place.
- **Scoop:**
  ```powershell
  scoop install https://github.com/jpetrucciani/jet/releases/latest/download/jet.json
  # later
  scoop update jet
  ```
- **Portable ZIP:** Unzip anywhere, keeping `conpty.dll` and `OpenConsole.exe` beside `jet.exe` (a newer ConPTY than Windows ships inbox).

### macOS (Apple Silicon)

1. Download the `jet-*-macos-arm64.zip` archive and drag `jet.app` to `/Applications`.
2. `jet.app` is not notarized yet—allow it in **System Settings → Privacy & Security**, or strip the quarantine attribute:
   ```sh
   xattr -dr com.apple.quarantine /Applications/jet.app
   ```
3. `jet-cli` is bundled inside `jet.app/Contents/MacOS/jet-cli`.

### Linux

Download `jet-*-linux-x86_64.tar.gz` and place `jet` and `jet-cli` on your `PATH`.

Requirements:
- Vulkan (or OpenGL) GPU driver
- Wayland or X11
- glibc 2.35+ (Ubuntu 22.04 or newer)
- x86_64 CPU with AVX2 (`x86-64-v3`: Intel Haswell, AMD Zen, or newer)

### jetmux (Servers)

Download the static tarball for your server architecture (`linux-x86_64`, `linux-aarch64`, or `macos-arm64`) and untar `jetmux` (plus companion binaries `jetmux-web`, `jetmux-notify`, `jetmux-mcp`, `jetmux-rec`) onto `PATH`. Unlike desktop `jet`, `jetmux` runs on any x86_64 or aarch64 CPU.

### Nix & Home Manager

`default.nix` exports `jetmux`, `jetmux-static`, and `homeManagerModules.default`. See [Nix & Home Manager](/nix).

## First Run

Launch `jet` directly, or from a shell:

```sh
jet                        # open a window
jet ~/src/app              # open in a specific directory
jet --profile voyager      # open with a named profile
jet -e nvim README.md      # run a command
jet quake                  # toggle the quake window
```

Once inside `jet`, press `ctrl+shift+p` (`cmd+shift+p` on macOS) to open the **command palette**:

- Run **Open config** to open your config file (creating a commented starter copy of the full default config if none exists yet).
- Run **Choose theme** to preview ~900 built-in themes live as you arrow through them, then press `Enter` to write the selected theme to your config.

Every config edit hot-reloads on save. Validate your config anytime from a shell with:

```sh
jet config check
```

## Building from Source

Everything builds inside the pinned Nix dev shell (`nix-shell` or `direnv`), which provides Rust, Zig 0.15, and `libghostty`:

```sh
nix-shell --run "cargo run -p jet"
nix-shell --run "cargo run -p jetmux"
nix-shell --run check
```

---
layout: home

hero:
  name: jet
  text: Native GPU terminal & jetmux
  tagline: Ghostty's libghostty-vt emulation with a fast Rust + wgpu renderer for Windows, macOS, Linux and iOS, plus a tmux-style multiplexer that renders as native tabs.
  image:
    src: /jet.svg
    alt: jet
  actions:
    - theme: brand
      text: Get Started
      link: /getting-started
    - theme: alt
      text: Explore jetmux
      link: /jetmux
    - theme: alt
      text: View on GitHub
      link: https://github.com/jpetrucciani/jet

features:
  - icon: ⚡
    title: Ghostty Emulation + wgpu
    details: Built on libghostty-vt for rock-solid VT parsing, reflow, Kitty keyboard and graphics protocols, rendered with DirectX 12, Metal, or Vulkan.
  - icon: 🗂️
    title: Native Tabs for Remote jetmux
    details: Connect to a remote jetmux daemon over SSH and turn its sessions into native jet tabs and splits, drawn locally in your theme.
    link: /jetmux
    linkText: Learn about jetmux
  - icon: 🎨
    title: ~900 Themes & Ghostty Passthrough
    details: Ghostty's themes and config keys work out of the box, with live palette previews, automatic light/dark switching, and per-profile or per-host looks.
    link: /ghostty-and-themes
    linkText: Themes & Ghostty import
  - icon: 🧭
    title: Status Segments & Plumbing
    details: Powerline-style status segments in your title bar or tab bar that follow ssh and sudo, plus Plan 9–inspired Ctrl+click regex plumbing locally or over SSH.
    link: /profiles-and-plumbing
    linkText: Profiles & plumbing
  - icon: ⌨️
    title: Multi-Window Quake Mode
    details: Drop-down terminals on global hotkeys (including a keyboard hook for games on Windows), movable or locked, with independent profiles per edge.
    link: /quake
    linkText: Configure quake mode
  - icon: 🤖
    title: Scriptable CLI, Web UI & MCP
    details: Drive windows with jet-cli, browse sessions on your phone with jetmux-web, roam over UDP with jetmux remote, or let agents work via jetmux-mcp.
    link: /jetmux-companions
    linkText: Explore companions
---

### Windows & macOS

| Windows | macOS |
| --- | --- |
| ![jet on Windows](./screenshots/windows.png) | ![jet on macOS](./screenshots/macos.png) |

### Quick Example

```toml
include = ["local.toml"] # per-machine overrides; ignored if missing

[font]
family = "JetBrains Mono"
size = 13

[theme]
light = "Nu Disco Light"
dark = "Dracula+ High Contrast"

[window]
decorations = "custom"

[profiles.dev]
jetmux = { host = "voyager", session = "main", up = "dev" }

[hosts.prod]
match = '^prod-'
tab-color = "#cc3333"
theme = "Red Alert"

[[status.segments]]
text = "{user}@{host}"
[[status.segments]]
text = "{dir}"
```

[Read the Getting Started guide →](/getting-started)

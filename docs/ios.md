# jet for iOS

`jet` for iOS is a companion native iPhone and iPad app powered by the same open-source `libghostty-vt` terminal engine, GPU renderer, and `jetmux` UDP roaming protocol, with built-in SSH and SFTP.

## Highlights

- **Hosts & Profiles:** Manage SSH profiles (password, imported/generated Ed25519 keys, or hardware-backed **Secure Enclave** P-256 keys) and hosts (with auto-detected OS/distro icons, optional on-connect commands, snippets, jump hosts (`ssh -J`), local port forwards (`ssh -L`), and opt-in agent forwarding (`ssh -A`)).
- **Security:** Keys stay on-device in the Keychain; profiles can require Face ID or passcode per use; app-switcher privacy cover, app lock, and automatic clipboard expiration (1 minute).
- **Files App SFTP:** Mount any trusted host directly in the iOS Files app over SFTP to browse, open, upload, rename, move, and delete files.
- **Live Activities:** Active sessions appear on the Lock Screen and Dynamic Island (showing the host's OS icon and connecting, connected, or paused status, and dismissing automatically when closed or disconnected).
- **Multi-Session & Touch UX:** Keep multiple sessions running concurrently; pinch to zoom font size, long-press and drag to select & copy, tap links to open, and use the accessory key bar (or draggable floating glass modifier/arrow pad on iPad and wide screens).
- **Shortcuts:** Includes **"Run a Command on a Host"** (returns stdout without opening the app) and **"Open a Session"**.
- **Themes & Fonts:** Full ~900 Ghostty + `jet` theme library with live search/preview, bundled JetBrains Mono, Cascadia Code, Hack, and Symbols Nerd Font.
- **jetmux UDP Roaming:** Enable roaming on a host to start `jetmux remote-serve` over SSH and switch immediately to encrypted UDP (ports `60001–61000`), surviving backgrounding, sleep, and Wi-Fi ↔ cellular switches without re-authenticating.

## Using jetmux Roaming from iOS

Install `jetmux` on your remote host (see [Getting Started](/getting-started) and [Roaming](/jetmux-sessions#roaming)) and ensure UDP ports `60001–61000` are reachable directly from your device (for example over Tailscale or a local network). When roaming is enabled for a host in `jet` for iOS, SSH is used only to bootstrap `jetmux remote-serve`, and the session continues over UDP across backgrounding and network changes.

## Support

Need help, found a bug, or have a feature request for `jet` on iOS?

- **GitHub Issues:** [github.com/jpetrucciani/jet/issues](https://github.com/jpetrucciani/jet/issues)
- **Email:** [support@gemologic.dev](mailto:support@gemologic.dev)
- **Privacy Policy:** [jet.gemologic.dev/privacy](/privacy)

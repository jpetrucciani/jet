# Privacy Policy

*Last updated: December 14, 2026*

`jet` (for Windows, macOS, Linux, and iOS) and `jetmux` are built to run entirely under your control. **We do not collect, store, sell, or share any personal data.**

## Data Collection

- **No analytics or telemetry:** `jet` does not include analytics, crash-reporting SDKs, advertising frameworks, or tracking of any kind.
- **No accounts:** `jet` does not require signing in or creating an account with us.
- **No servers in the middle:** We do not operate relay, sync, or telemetry servers for `jet`.

## Data Stored on Your Device

Everything you configure stays locally on your device:

- **Hosts, profiles, snippets, and preferences** are stored locally on your device (in your config directory on desktop, or local app storage on iOS).
- **Passwords and SSH private keys (iOS)** are stored in your device's **Keychain** (and hardware-backed **Secure Enclave** for P-256 keys). They are never exported when you export host configurations and never leave your device except to authenticate directly with the servers you connect to.
- **Clipboard & screen privacy (iOS):** Optional Face ID / passcode app lock, automatic app-switcher privacy covers, and optional automatic clipboard clearing (1 minute, local-only) keep terminal output private on your device.

## Network Connections

`jet` only makes network connections to the remote hosts you explicitly configure (via SSH, SFTP in the Files app, or `jetmux` encrypted UDP roaming). Connection contents, commands, files, and terminal output are transmitted directly between your device and your servers and are never visible to us.

## Third-Party Services

`jet` does not integrate third-party analytics, ad networks, or data brokers. On iOS, app purchases, updates, and optional Apple diagnostics (if you have opted in at the OS level) are handled directly by Apple under Apple's privacy policy.

## Changes

If this policy ever changes, we will update this page and its date above.

## Contact

If you have questions about privacy or `jet`, please open an issue at [github.com/jpetrucciani/jet/issues](https://github.com/jpetrucciani/jet/issues) or email [support@gemologic.dev](mailto:support@gemologic.dev).

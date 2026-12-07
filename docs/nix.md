# Nix & Home Manager

`default.nix` exports `jetmux` (all 5 binaries: `jetmux`, `jetmux-web` with embedded UI, `jetmux-notify`, `jetmux-mcp`, `jetmux-rec`), `jetmux-static` (fully static musl `jetmux`), and `homeManagerModules.default`.

## Home Manager Module

```nix
{ pkgs, ... }:
let
  jet = import (fetchTarball {
    # Pin a specific commit sha in your configuration
    url = "https://github.com/jpetrucciani/jet/archive/main.tar.gz";
  }) { };
in {
  imports = [ jet.homeManagerModules.default ];

  programs.jet = {
    enable = true;
    settings = {
      font.size = 13;
      theme.name = "Poimandres";
      status.segments = [
        { text = "{user}@{host}"; }
        { text = "{dir}"; }
      ];
      jetmux.prefix = "C-a";
    };
  };

  programs.jetmux = {
    enable = true;
    service = true; # runs `jetmux daemon` as a systemd user service
    settings = {
      persist.interval = 300;
      bar.style = "powerline";
    };
  };
}
```

### Module Options

- `programs.jet.enable` — Write `~/.config/jet/config.toml` from `programs.jet.settings`.
- `programs.jet.settings` — Attrset serialized to TOML (same schema as [Full config.toml](/reference-config)).
- `programs.jetmux.enable` — Install `jetmux` (and its companions) into `home.packages`.
- `programs.jetmux.package` — Override the package (defaults to `jet.jetmux`; can be set to `jet.jetmux-static`).
- `programs.jetmux.settings` — Write `~/.config/jetmux/config.toml` (layered on top of `jet`'s config).
- `programs.jetmux.service` — Enable `systemd.user.services.jetmux` (`Restart = "on-failure"`, compatible with in-place `jetmux upgrade`).

## Standalone Package Builds

```sh
nix-build -A jetmux
nix-build -A jetmux-static
```

# modular-resource-viewer

A small native Linux dashboard. Give it a JSON file describing a grid of
command-driven modules; it runs those commands as your user on a timer and
draws the results in a single window. No daemon, no web stack, no persistence.

## Quick start

```sh
nix develop
cargo run -- test.json
cargo run -- examples/full.json
```

`test.json` is the small smoke test. `examples/full.json` demonstrates every
module type. Press `Escape` or close the window to quit.

## Build

```sh
nix build
./result/bin/modular-resource-viewer test.json
```

## Arch Linux

A VCS `PKGBUILD` lives in [`packaging/arch/`](packaging/arch/). It builds the
latest upstream source and installs the desktop entry, icon, docs, examples,
and a default config:

```sh
git clone https://github.com/SDG-Den/modular-resource-viewer.git
cd modular-resource-viewer/packaging/arch
makepkg -si
```

See [`packaging/arch/README.md`](packaging/arch/README.md) for local-checkout
builds, config overrides, autostart, and package checks.

## Configuration

The full schema — global fields, every module, return/display types, grid
layout, theme roles, Stylix/base16 support, and the execution model — is
documented in [`docs/configuration.md`](docs/configuration.md).

The short version:

```json
{
  "theme": "./theme.json",
  "gridwidth": 16,
  "gridheight": 9,
  "fullscreen": true,
  "updaterate": 2,
  "modules": [
    {
      "type": "speedometer",
      "title": "CPU",
      "command": "top -bn 2 -d 0.01 | grep '^%Cpu' | tail -n 1 | awk '{print $2+$4+$6}'",
      "returntype": "float",
      "displaytype": "percent",
      "gridpos": "0,0",
      "gridsize": "4,4",
      "warnlevel": 80,
      "critlevel": 95
    }
  ]
}
```

Modules: `speedometer`, `meter`, `graph`, `value`, `raw`, `log`, `bool`,
`switch`.

Themes are plain JSON color roles. Base16 palettes (including files generated
by Stylix) are also accepted. See the theme section of the configuration doc.

## Scope

This is intentionally a single-view runner, not a monitoring platform:

- One config, one window, one process. With no config, the window opens with a
  message explaining where to put one.
- Each module has a small `RUN` button that runs its command immediately.
- Commands run sequentially on a worker thread with a timeout.
- No plugin system; flexibility comes from arbitrary commands and the module
  types.
- No config/theme hot-reload; restart to apply changes.
- Graph history and log tails live in RAM and disappear on exit.
- No daemon, service, tray icon, notifications, or network listener.

Arch packaging is not included yet; the Nix flake provides the dev shell and
package.

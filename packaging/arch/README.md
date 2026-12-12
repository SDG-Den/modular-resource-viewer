# Arch Linux installation

This directory contains a VCS `PKGBUILD` for `modular-resource-viewer-git`. It
builds the latest commit from the upstream Git repository and installs the
binary, desktop entry, icon, documentation, examples, and a default config.

## Prerequisites

```sh
sudo pacman -S --needed base-devel git
```

## Install from the upstream repository

```sh
git clone https://github.com/SDG-Den/modular-resource-viewer.git
cd modular-resource-viewer/packaging/arch
makepkg -si
```

`makepkg` will read the dependencies from the `PKGBUILD`, build the release
binary, run the unit tests, and install the package as
`modular-resource-viewer-git`.

The command is:

```sh
modular-resource-viewer
```

It also appears in the application menu as **Modular Resource Viewer**.

## Build an uncommitted local checkout

The VCS source fetches from Git, so local changes must be committed. To build
the current checkout instead of the remote URL:

```sh
cd packaging/arch
MRV_REPO="file://$(realpath ../..)" makepkg -si
```

Commit your changes first; `git` sources only include committed history.

## Configuration

The package installs a default config and theme:

```text
/etc/xdg/modular-resource-viewer/config.json
/etc/xdg/modular-resource-viewer/theme.json
```

Override them without touching package files:

```sh
mkdir -p ~/.config/modular-resource-viewer
cp /etc/xdg/modular-resource-viewer/config.json ~/.config/modular-resource-viewer/config.json
cp /etc/xdg/modular-resource-viewer/theme.json  ~/.config/modular-resource-viewer/theme.json
$EDITOR ~/.config/modular-resource-viewer/config.json
```

Or launch with an explicit file:

```sh
modular-resource-viewer /path/to/config.json
```

See [`docs/configuration.md`](../../docs/configuration.md) for the full schema,
including `onclick`, monitor selection, themes, and Stylix/base16 support.

## Autostart

The package does not auto-start the viewer. To start it with your desktop
session, copy the desktop entry:

```sh
mkdir -p ~/.config/autostart
cp /usr/share/applications/modular-resource-viewer.desktop ~/.config/autostart/
```

Edit the `Exec=` line if you want an explicit config path. Monitor selection is
controlled by the `monitor` field in the config; it is best-effort on Wayland
because the compositor controls window placement.

## Rebuild / upgrade

```sh
cd modular-resource-viewer/packaging/arch
git pull
makepkg -si
```

Use `makepkg -sif` if you need to force a rebuild.

## Package checks

If you have the packaging tools installed:

```sh
namcap PKGBUILD
namcap modular-resource-viewer-git-*.pkg.tar.zst
desktop-file-validate /usr/share/applications/modular-resource-viewer.desktop
appstreamcli validate /usr/share/metainfo/modular-resource-viewer.metainfo.xml
```

For an AUR submission, generate the metadata from this directory:

```sh
makepkg --printsrcinfo > .SRCINFO
```

## Uninstall

```sh
sudo pacman -Rns modular-resource-viewer-git
```

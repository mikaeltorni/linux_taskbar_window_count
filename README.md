# Linux Taskbar Window Count for GNOME Shell

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

Linux Taskbar Window Count is a GNOME Shell extension that shows per-app window counts on taskbar icons by monitor and workspace.

If you have three terminal windows open, the terminal icon shows a small **3**. This helps you notice windows hidden behind others without opening an overview. It is for GNOME users with a dock or taskbar, especially on several monitors, and works with Ubuntu Dock and Dash to Panel.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_taskbar_window_count)](https://github.com/mikaeltorni/linux_taskbar_window_count/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_taskbar_window_count)](https://github.com/mikaeltorni/linux_taskbar_window_count/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_taskbar_window_count)](https://github.com/mikaeltorni/linux_taskbar_window_count/issues)
[![Tested on Ubuntu 24.04](https://img.shields.io/badge/tested%20on-Ubuntu%2024.04-E95420?logo=ubuntu&logoColor=white)](https://releases.ubuntu.com/24.04/)
[![GNOME Shell 45–50](https://img.shields.io/badge/GNOME%20Shell-45%E2%80%9350-4A86CF?logo=gnome&logoColor=white)](https://www.gnome.org/)
[![MIT license](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE.md)

![Diagram showing a terminal icon with a count of three on the monitor with three windows and no badge on the monitor with one window](docs/window-count-scope.svg)

[Quickstart](#gnome-taskbar-window-count-quickstart) · [Features](#window-count-badge-features) · [Requirements](#requirements) · [Install](#install-the-gnome-shell-window-count-extension) · [Usage](#use-the-window-count-badges) · [Configuration](#customize-window-count-badges) · [FAQ](#frequently-asked-questions) · [Documentation](#documentation)

## GNOME taskbar window-count quickstart

Run these commands as your normal user, inside a GNOME session:

```bash
git clone https://github.com/mikaeltorni/linux_taskbar_window_count.git
cd linux_taskbar_window_count
bash install.sh --default
```

Log out and back in if no badge appears. Then open two windows of the same app and look at its taskbar icon.

## Window-count badge features

- **See open windows at a glance.** Each app icon shows its number of windows.
- **Count each monitor separately.** An icon counts only the windows on its own monitor.
- **Count one workspace or all of them.** The default is the current workspace.
- **Keep the taskbar quiet.** Badges appear from two windows by default, and you can change that number.
- **Match your desktop.** Change the badge's corner, text color, background and size.
- **Change settings live.** The settings window takes effect without a restart.

The extension only displays counts. It does not move windows, add shortcuts or replace your dock.

## Requirements

- **Desktop:** GNOME Shell 45–50, as declared in `metadata.json`, with Ubuntu Dock or Dash to Panel.
- **Tested on:** Ubuntu 24.04.5 LTS (x86_64), GNOME Shell 46, X11. The other GNOME versions and Wayland are declared or expected to work but were not tested live.
- **Packages:** `glib-compile-schemas` (Ubuntu package `libglib2.0-bin`) and Rust 1.75 or newer to build a small helper. Docker or Podman can build it instead of a local Rust toolchain.

On Ubuntu, install the missing packages first:

```bash
sudo apt install -y cargo libglib2.0-bin
```

No account, key or other repository is needed.

If Cargo is unavailable, the installer can reuse a current `dist/wwc-tools` or build with Docker or Podman. It can reuse a current `target/release/wwc-tools` only when neither container engine is available. A failed build or copy stops installation and leaves the previous helper intact.

## Install the GNOME Shell window-count extension

The [quickstart](#gnome-taskbar-window-count-quickstart) installs everything with default settings. To choose features from a menu, run:

```bash
bash install.sh
```

The installer runs without `sudo` and puts the extension in your own account, in `~/.local/share/gnome-shell/extensions/workspace-window-count@local`. It then turns the extension on in GNOME. Only the `apt install` command above needs `sudo`. The project can also be installed through [Mt_stack](https://github.com/mikaeltorni/mt_stack), which offers it alongside related Linux desktop tools.

### Check, update and uninstall the extension

```bash
# Check that GNOME sees the extension
gnome-extensions info workspace-window-count@local

# Update the files but keep your badge settings
git pull
bash install.sh --select ""

# Remove the extension
gnome-extensions disable workspace-window-count@local
gnome-extensions uninstall workspace-window-count@local
```

Running `--default` again resets the badge settings to their defaults. After an update, log out and back in so GNOME loads the new code. On X11, if the managed reload helper is installed, you can run `"$HOME/.local/bin/gnome-shell-reload"` instead. It sounds a warning before restarting GNOME Shell in place.

Removing the extension keeps your saved badge settings, so they return if you install it again. The [installer reference](docs/installer.md#remove-saved-settings) shows how to delete them.

## Use the window-count badges

The badges work as soon as the extension is enabled. Open the settings window with:

```bash
gnome-extensions prefs workspace-window-count@local
```

### Installer commands

| Command | What it does |
| --- | --- |
| `bash install.sh` | Open the feature menu; without a terminal, install the defaults |
| `bash install.sh --default` / `--all` | Install default or all components without questions |
| `bash install.sh --select a,b` | Install the extension and apply only the named components |
| `bash install.sh --config NAME` | Use a saved selection from `installation_configs/` |
| `bash install.sh --reconfigure a,b` | Apply the named components' settings again |
| `bash install.sh --uninstall a,b` | Reset the named components to defaults; the extension stays |
| `bash install.sh --list-components` | List component names |
| `bash install.sh --detect` | Show which components are installed |
| `bash install.sh --export-selection` | Print the selection as JSON without installing |
| `bash install.sh --help` | Show usage |

The components are `badge_position`, `count_threshold`, `workspace_scope` and `badge_appearance`. The [installer reference](docs/installer.md) covers every other option.

## Customize window-count badges

Change these settings in the settings window, through GSettings (GNOME's settings store), or with an environment variable when you install.

| Variable | Default | What it does | GSettings key |
| --- | --- | --- | --- |
| `TWC_BADGE_POSITION` | `bottom-right` | Badge corner: `top-left`, `top-right`, `bottom-left` or `bottom-right` | `badge-position` |
| `TWC_COUNT_THRESHOLD` | `2` | Fewest windows that show a badge, 1–999 | `count-threshold` |
| `TWC_COUNT_ALL_WORKSPACES` | `false` | `true` counts windows on every workspace | `count-all-workspaces` |
| `TWC_BADGE_TEXT_COLOR` | `#ffffff` | Number color, as any CSS color | `badge-text-color` |
| `TWC_BADGE_BACKGROUND_COLOR` | `transparent` | Background color, as any CSS color | `badge-background-color` |
| `TWC_BADGE_FONT_SIZE` | `18` | Number size in pixels, 6–64 | `badge-font-size` |

On vertical panels, `bottom-right` moves to the bottom left.

Each variable applies when its component is installed or reconfigured, so it does nothing after installation until you run the installer again. Changes in the settings window or through GSettings apply at once, without a restart.

Set a variable while installing:

```bash
TWC_COUNT_THRESHOLD=1 bash install.sh --select count_threshold
```

Or change the stored setting at any time:

```bash
TWC_SCHEMA_DIR="$HOME/.local/share/gnome-shell/extensions/workspace-window-count@local/schemas"
gsettings --schemadir "$TWC_SCHEMA_DIR" set org.gnome.shell.extensions.workspace-window-count count-threshold 1
```

The [configuration reference](docs/configuration.md) has more examples and the build and logging variables.

## Frequently asked questions

### Why do no badges appear after installation?

Run `gnome-extensions info workspace-window-count@local` to check that the extension is enabled, then log out and back in. Open at least two windows of one app on the same monitor and workspace, because a single window has no badge by default.

### Why is the badge hidden when an app has one window?

The default count threshold is two windows. Set `count-threshold` to `1` in the
extension settings to show a badge for a single window.

### Are window counts separated by monitor?

Yes. Each taskbar icon counts that app's windows on the monitor associated with
that icon.

### Can the extension count windows on every workspace?

Yes. Enable **Count all workspaces** in the extension settings, or set
`count-all-workspaces` to `true` with GSettings.

### Which GNOME Shell versions does the extension support?

The extension metadata lists GNOME Shell versions 45 through 50. The project is
tested on Ubuntu 24.04.5 LTS with GNOME Shell 46 on X11.

### How can I see what the installer can configure?

Run `bash install.sh --list-components` from the checkout. It prints the
component IDs, labels, and defaults without changing desktop settings.

## Documentation

- [Configuration reference](docs/configuration.md)
- [Installer reference](docs/installer.md)
- [Development and testing](docs/development.md)

Read [AGENTS.md](AGENTS.md) and the development guide before contributing. Report problems in the [issue tracker](https://github.com/mikaeltorni/linux_taskbar_window_count/issues).

## Related GNOME taskbar projects

Both are optional; the badges work without them.

- [Linux Automatic Window Tiling](https://github.com/mikaeltorni/linux_automatic_window_tiling) arranges windows with a shortcut.
- [Linux Taskbar Monitor](https://github.com/mikaeltorni/linux_taskbar_monitor) shows CPU, memory, disk, network and GPU use in the panel.

## License and disclaimer

This project uses the [MIT license](LICENSE.md). It is provided "as is", without warranty, and is not designed for safety-critical or other high-risk use. Read the [full disclaimer](docs/disclaimer.md).

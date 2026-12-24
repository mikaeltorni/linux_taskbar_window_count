# Window-count badge configuration

[Back to the README](../README.md)

## Installer components and defaults

The installer exposes a component manifest for the desktop setup chain and
provides its own component selection in a standalone checkout. The **core deploy**
(copying the extension, compiling its GSettings schema, and enabling it) always
runs first, so the window-count badge works no matter which components are
selected. Each component below then writes one part of the configuration; all
are **default-on**, so a plain install reproduces the built-in behavior.

| Component id | What it configures | Default | Env override |
|---|---|---|---|
| `badge_position` | Corner the badge sits in | `bottom-right` (bottom-left on vertical panels) | `TWC_BADGE_POSITION` |
| `count_threshold` | Minimum window count to show the badge | `2` | `TWC_COUNT_THRESHOLD` |
| `workspace_scope` | Count current workspace only vs. all workspaces | current only (`false`) | `TWC_COUNT_ALL_WORKSPACES` |
| `badge_appearance` | Badge text/background color and font size | `#ffffff` / `transparent` / `18` | `TWC_BADGE_TEXT_COLOR`, `TWC_BADGE_BACKGROUND_COLOR`, `TWC_BADGE_FONT_SIZE` |

The `bottom-right` setting adapts to the orientation of Dash to Panel, Ubuntu
Dock, and Dash to Dock. Other corner choices retain their literal placement.
The default size is 18px. Font sizes can be set from 6px through 64px.

## Change badge settings at runtime

Every component setting is also editable live — open the extension's settings in
the GNOME Extensions app (backed by `prefs.js`), or use:

```bash
gnome-extensions prefs workspace-window-count@local
```

For command-line settings, point GSettings at the installed extension's schema:

```bash
TWC_SCHEMA_DIR="$HOME/.local/share/gnome-shell/extensions/workspace-window-count@local/schemas"
gsettings --schemadir "$TWC_SCHEMA_DIR" set org.gnome.shell.extensions.workspace-window-count badge-position 'top-right'
gsettings --schemadir "$TWC_SCHEMA_DIR" set org.gnome.shell.extensions.workspace-window-count count-threshold 1
gsettings --schemadir "$TWC_SCHEMA_DIR" set org.gnome.shell.extensions.workspace-window-count count-all-workspaces true
gsettings --schemadir "$TWC_SCHEMA_DIR" set org.gnome.shell.extensions.workspace-window-count badge-text-color '#000000'
gsettings --schemadir "$TWC_SCHEMA_DIR" set org.gnome.shell.extensions.workspace-window-count badge-background-color 'rgba(0,0,0,0.6)'
gsettings --schemadir "$TWC_SCHEMA_DIR" set org.gnome.shell.extensions.workspace-window-count badge-font-size 24
```

Full key reference for schema
`org.gnome.shell.extensions.workspace-window-count`:

| Key | Type | Range | Default |
| --- | --- | --- | --- |
| `badge-position` | enum `top-left`/`top-right`/`bottom-left`/`bottom-right` | — | `'bottom-right'` (adapts to `bottom-left` on vertical panels) |
| `count-threshold` | int | 1–999 | `2` |
| `count-all-workspaces` | bool | — | `false` |
| `badge-text-color` | string (color) | — | `'#ffffff'` |
| `badge-background-color` | string (color) | — | `'transparent'` |
| `badge-font-size` | int | 6–64 | `18` |

Settings apply **live** with no Shell reload. If the GSettings schema is not
available (e.g. it failed to compile), the extension falls back to its built-in
defaults so the badge still works. The extension registers **no keyboard
shortcuts** — the badge is passive.

## Environment variable reference

All of these are optional. Set them in front of the install command. The
installer prints a notice when one is already set in your shell, a shell startup
file, `/etc/environment` or your systemd user session.

| Variable | Default | What it does |
| --- | --- | --- |
| `TWC_BADGE_POSITION` | `bottom-right` | Badge corner: `top-left`, `top-right`, `bottom-left` or `bottom-right` |
| `TWC_COUNT_THRESHOLD` | `2` | Fewest windows that show a badge (1–999) |
| `TWC_COUNT_ALL_WORKSPACES` | `false` | `true` counts windows on every workspace |
| `TWC_BADGE_TEXT_COLOR` | `#ffffff` | Number color |
| `TWC_BADGE_BACKGROUND_COLOR` | `transparent` | Badge background color |
| `TWC_BADGE_FONT_SIZE` | `18` | Number size in pixels (6–64) |
| `TWC_BIN` | `dist/wwc-tools` in the checkout | Use an already built helper program |
| `TWC_RUST_IMAGE` | `rust:1.99.1-bookworm` | Container image used to build the helper with Docker or Podman |
| `TWC_LOG_DIR` | `.log/` in the checkout | Directory for installer and helper logs |
| `TWC_INSTALL_LOG` | `install.log` inside the log directory | Installer log file |

Badge variables are used only when the matching component is installed or
reconfigured. `--default` applies all four components, so any badge variable you
leave out goes back to its default.

`TWC_SCHEMA_DIR` in the examples above is only a shortcut for those commands.

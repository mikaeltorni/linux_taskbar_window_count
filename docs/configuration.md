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

Build/diagnostic environment overrides: `TWC_BIN` selects a prebuilt
`wwc-tools` binary, `TWC_RUST_IMAGE` (default `rust:1.99.1-bookworm`) selects
the container image for the build fallback, and `TWC_LOG_DIR` / `TWC_INSTALL_LOG`
redirect helper and installer logs.

## Environment variable reference

All environment variables owned by this repository use the `TWC_` prefix
(**T**askbar **W**indow **C**ount). `install.sh` prints a notice when any of
them is already set in the current environment, a shell rc file,
`/etc/environment`, or the systemd user environment.

| Variable | Meaning | Default | Read / written |
| --- | --- | --- | --- |
| `TWC_BADGE_POSITION` | Badge corner (enum of the schema) | `bottom-right` | read by `lib/window_count_setup.sh` (`wwc_configure_position`) |
| `TWC_COUNT_THRESHOLD` | Minimum window count to show the badge (1–999) | `2` | read by `lib/window_count_setup.sh` (`wwc_configure_threshold`) |
| `TWC_COUNT_ALL_WORKSPACES` | Count across all workspaces | `false` | read by `lib/window_count_setup.sh` (`wwc_configure_workspace_scope`) |
| `TWC_BADGE_TEXT_COLOR` | Numeral color | `#ffffff` | read by `lib/window_count_setup.sh` (`wwc_configure_appearance`) |
| `TWC_BADGE_BACKGROUND_COLOR` | Badge background color | `transparent` | read by `lib/window_count_setup.sh` (`wwc_configure_appearance`) |
| `TWC_BADGE_FONT_SIZE` | Font size px (6–64) | `18` | read by `lib/window_count_setup.sh` (`wwc_configure_appearance`) |
| `TWC_SCHEMA_DIR` | Schema dir for manual `gsettings --schemadir` calls | none | used only by the `gsettings` examples above; the installer only reports that it is set |
| `TWC_BIN` | Prebuilt `wwc-tools` binary path | repo `dist/wwc-tools` | read/exported by `lib/wwc_bin.sh`, `lib/component_runtime.sh` |
| `TWC_RUST_IMAGE` | Container image for the build fallback | `rust:1.99.1-bookworm` | read by `scripts/build_wwc_tools.sh` |
| `TWC_LOG_DIR` | Centralized Bash log directory | repo `.log/` | read by `lib/logging.sh` and `src/logging.rs` (was `TASKBAR_WINDOW_COUNT_LOG_DIR`) |
| `TWC_INSTALL_LOG` | Installer log file | `$TWC_LOG_DIR/install.log` | read by `lib/logging.sh` |
| `TWC_LOG_COMPONENT` | Label for stderr log lines | `linux_taskbar_window_count` | read by `lib/logging.sh` |
| `TWC_LOGGING_SH_LOADED` | Source guard for `lib/logging.sh` | unset | read by `lib/logging.sh` |
| `TWC_EXTENSION_UUID` | GNOME Shell extension UUID | `workspace-window-count@local` | read/exported by `install.sh`, `lib/window_count_setup.sh` |
| `TWC_SCHEMA_ID` | GSettings schema ID of the extension | `org.gnome.shell.extensions.workspace-window-count` | read/exported by `install.sh`, `lib/window_count_setup.sh` |
| `TWC_ENABLED_EXTENSIONS_SCHEMA` | Schema holding the enabled-extensions list | `org.gnome.shell` | read/exported by `install.sh`, `lib/window_count_setup.sh` |
| `TWC_ENABLED_EXTENSIONS_KEY` | Key holding the enabled-extensions list | `enabled-extensions` | read/exported by `install.sh`, `lib/window_count_setup.sh` |

Not owned by this repository (kept as-is): `ISC_RECEIPT_DIR`
(installer-framework receipt root, default `~/.local/state/isc/receipts`),
`MT_STACK_VM_TEST` (`1` enables the VM badge checks in tests), and generic
system/toolchain variables (`PATH`, `HOME`, `XDG_*`, `CARGO_HOME`, …).

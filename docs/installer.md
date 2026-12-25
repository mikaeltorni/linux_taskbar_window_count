# Window-count extension installer reference

[Back to the README](../README.md)

## Run the installer

Run this repository's installer from the checkout as the desktop user, with a
running GNOME session. On Ubuntu, install any missing build dependencies first:

```bash
sudo apt install -y -o Dpkg::Options::="--force-confold" cargo libglib2.0-bin
```

The user-level installer itself runs without `sudo`:

```bash
bash install.sh
```

With a terminal, the installer opens a component menu. Without a terminal, it
deploys the extension and all default-on components. To install all default-on
components without prompts, use `bash install.sh --default`.

| Command | Behavior |
| --- | --- |
| `bash install.sh` | Open the component menu in a terminal; without a TTY, use default-on components. |
| `bash install.sh --default` | Deploy the extension core and all default-on components without prompts. |
| `bash install.sh --all` | Deploy the extension core and every component without prompts. |
| `bash install.sh --select count_threshold,badge_position` | Deploy the core and only the named components. |
| `bash install.sh --select ""` | Deploy the core while preserving existing badge settings. |
| `bash install.sh --config NAME` | Load the named file from `installation_configs/` for the selection. |
| `bash install.sh --reconfigure badge_position,count_threshold` | Re-apply the named components' configuration. |
| `bash install.sh --uninstall badge_position,count_threshold` | Uninstall the named components. |
| `bash install.sh --auth` | Accept the setup chain's authentication flag; this installer performs no Git downloads. |
| `bash install.sh --list-components` | Print component IDs and labels without deploying. |
| `bash install.sh --list-configurable-components` | Print nested configuration components; empty in this repository. |
| `bash install.sh --list-select-configure-components` | Print configure-on-selection components; empty in this repository. |
| `bash install.sh --list-component-config-values` | Print nested configuration values; empty in this repository. |
| `bash install.sh --configure-component ID` | Report that no nested configuration screen exists, with exit status 2. |
| `bash install.sh --detect` | Print each component's installed or absent state. |
| `bash install.sh --export-selection` | Print the resolved component selection as JSON without deploying or changing settings. |
| `bash install.sh --help` | Show the complete installer usage. |

Arguments and component IDs are validated before deployment. Unknown options,
unexpected positional arguments, missing option values, conflicting modes, and
unknown or duplicate component IDs return status 2 without changing files or
desktop settings. Component IDs
are literal names separated by commas or whitespace; quoted filename patterns
such as `"*"` are rejected. Cancelling the terminal menu also leaves the desktop
unchanged. An explicitly empty selection (`--select ""`) remains a valid core
deployment.

Saved configurations contain a `components` object keyed by the listed IDs,
with an object of fields for each component. The `on` flag selects whether that
component runs. Flags accept numeric `0`/`1`, JSON `false`/`true`, or strings
`"0"`/`"1"`, `"false"`/`"true"`, and `"off"`/`"on"`. Missing flags in an explicit
config are disabled. Installation and JSON export use the same validation and
normalization; malformed configs or unknown config IDs fail before deployment.
Component values still come from the [environment variables](configuration.md#environment-variable-reference).

Export accepts the config option in either order:

```bash
bash install.sh --export-selection --config empty
```

## Interactive menu and accepted forms

The command table under [Run the installer](#run-the-installer)
shows the component IDs and supported operations. `--config` accepts a local
name in `installation_configs/`, with or without the `.json` suffix. The
`--config=NAME`, `--select=ID,...`, `--reconfigure=ID,...`,
`--uninstall=ID,...` and `--configure-component=ID` forms are also accepted.

In the line menu, Enter selects defaults from the displayed configuration
file, `-` selects no installation components, and `q` cancels. Enter
removal IDs at the second prompt. The first run builds the installer helper
before the menu opens; cancelling the menu changes no settings. A confirmed selection resolves the configuration
before applying changes. An empty `--uninstall ""` is a no-op, and
removal-only requests skip core deployment.
User configuration and other installed components are retained.
## Detect, reconfigure, and uninstall components

This installer tracks what it has installed and can re-apply or remove it, so you
can refresh configuration after a repo update or cleanly back a feature out.

```bash
bash install.sh --detect            # show each component as installed|absent
bash install.sh --reconfigure badge_position,count_threshold
bash install.sh --uninstall badge_position,count_threshold
```

The standalone terminal menu lists component IDs and asks which to install or
reconfigure, followed by which to uninstall. Enter accepts the default install
selection or an empty uninstall selection; `q` cancels component selection.
Use comma-separated or space-separated IDs. Detection uses a live check where
deterministic and otherwise an install receipt under
`${XDG_STATE_HOME:-~/.local/state}/isc/receipts/linux_taskbar_window_count/`.
When invoked as root for a desktop user, the default receipt directory is
under that user's home and receipt writes/removal run as that user. The
caller's root-owned `XDG_STATE_HOME` is ignored; `ISC_RECEIPT_DIR` can explicitly
override the receipt base directory.

Every knob here uses the receipt rather than a live check on purpose. Each one
writes a settings value that is often identical to the schema default the
extension already ships, so no live probe can tell "the installer applied this
knob" from "the extension shipped that value" — and a probe for the schema
itself would report all four as installed the moment the always-installed
extension core deploys it, which made non-interactive runs skip every knob.
Uninstalling a knob resets its key(s) to the schema default; the extension core
is never removed by a knob's uninstall.

## Remove saved settings

`--uninstall` resets the named badge settings but keeps the extension. To remove
everything, first remove the extension:

```bash
gnome-extensions disable workspace-window-count@local
gnome-extensions uninstall workspace-window-count@local
```

Then delete the saved badge settings and the installer's record of what it
installed. This cannot be undone. The first command needs the `dconf-cli` package:

```bash
dconf reset -f /org/gnome/shell/extensions/workspace-window-count/
rm -rf ~/.local/state/isc/receipts/linux_taskbar_window_count
```

## Where the extension is installed

The installer deploys extension files from `workspace-window-count@local/` to:

```text
$TARGET_HOME/.local/share/gnome-shell/extensions/workspace-window-count@local
```

It then appends `workspace-window-count@local` to:

```text
org.gnome.shell enabled-extensions
```

## Repeated installs

- Existing extension files are overwritten by the same source files.
- GSettings append logic de-duplicates entries and preserves already-enabled
  extensions. If reading that list fails, it skips the write and reports a
  warning rather than replacing existing state with an empty list.
- `--default` reapplies default component settings; use `--select ""` to update
  the extension files while keeping custom settings.
- Missing source directories produce a warning and skip only this feature.

## Dependencies

The extension and installer are self-contained. Component selection, command
handling, and install receipts are part of the bundled Rust helper, `wwc-tools`.
A standalone checkout installs without downloading another repository or
requiring access to a private installer framework.

Installation requires a running GNOME Shell desktop and the target user's
session bus and `gsettings`. `install.sh` builds the helper with Cargo 1.75 or
newer, and builds it again only when its sources change. `glib-compile-schemas`
(package `libglib2.0-bin`) enables live settings and the preferences dialog.
`Cargo.lock` uses format 3 so Ubuntu 24.04's packaged Cargo 1.75 can read it.
Docker/Podman can build `wwc-tools` when Cargo is unavailable; an existing fresh
helper binary also works without a toolchain. `--help`, `--detect`,
`--export-selection` and the list options work on their own before the first
build. Combined options, such as `--config NAME --export-selection`, need the
helper and build it when it is missing. JavaScript tests require Node.js 18.19 or newer, and the
installer tests require Python 3. The extension requires neither runtime.

If `glib-compile-schemas` is missing, the core deploy still completes and the
extension falls back to its built-in defaults. The extension metadata declares support for GNOME Shell versions 45 through 50.

## GNOME Shell reload

A reload is only needed when this extension's **code** changes; the running
Shell caches each extension's JS for its process lifetime, so the new code is
not picked up otherwise. (Changing the extension's own GSettings keys, by
contrast, applies live with no reload.) There is no non-disruptive
command-line hot-reload for edited extension source — `gnome-extensions
disable/enable` re-runs only the cached module, and the `Eval` /
`Meta.restart()` D-Bus path is locked down on GNOME 45+.

- X11 session: restart GNOME Shell in place with `Alt+F2` → type `r` → Enter
  (windows and applications are preserved).
- Wayland session: there is no in-place reload. Ask the user to log out and back
  in themselves; do not terminate GNOME Shell or the desktop session.

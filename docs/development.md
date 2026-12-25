# Developing the window-count extension

[Back to the README](../README.md)

## Extension structure

- `extension.js` owns the GNOME Shell lifecycle, signal connections, refresh
  scheduling, and reads the GSettings schema (with a built-in default fallback)
  to apply position, threshold, scope, and appearance live.
- `badgeLifecycle.js` creates, anchors, restyles, reuses, and destroys badge
  actors. It resolves panel orientation and uses an overlay layer to prevent
  the icon's box layout from collapsing the label.
- `windowDiscovery.js` counts application windows on the icon's monitor
  (current workspace or all workspaces) and discovers app-icon delegates in
  the Shell actor tree.
- `stylesheet.css` defines the default badge presentation; runtime color/size
  settings are applied as an inline style on top of it.
- `prefs.js` renders the GNOME Extensions settings dialog bound to the schema.
- `schemas/org.gnome.shell.extensions.workspace-window-count.gschema.xml`
  declares the customizable keys; the installer compiles it on deploy.
- `install.sh` finds or builds the Rust helper and starts it. Before the first
  build it answers single read-only options from the files in `installer/`.
- `installer/components.tsv`, `installer/help.txt` and
  `installer/default_selection.json` hold the component list, help and default
  export. The helper embeds the first two; a test keeps the third in sync.
- `wwc-tools` (Rust, `src/`) is the installer. `src/installer/` parses options,
  shows the menu, deploys the extension, writes settings and keeps receipts.
  `src/selection.rs` reads saved selections and `src/gsettings_strv.rs` edits
  GSettings lists.
- `scripts/build_wwc_tools.sh` builds the helper with Cargo, Docker or Podman and
  logs through `lib/logging.sh`.
- Installer messages go to `.log/install.log` and list edits to
  `.log/gsettings_strv.log`.

### Rust helper command

The build entrypoint is `bash scripts/build_wwc_tools.sh`. Its `--print` option
prints the built binary's absolute path; `--help` shows usage. The
`dist/wwc-tools --installer CHECKOUT [OPTIONS]` form is what `install.sh` runs.
With exactly one string argument, `dist/wwc-tools` edits a list and reads the
existing array from `CURRENT`:

```bash
CURRENT="@as ['one']" ./dist/wwc-tools "two words"
```

It prints `['one', 'two words']`, preserving existing values and removing
duplicates. The same binary also resolves saved installation selections:

```bash
./dist/wwc-tools --selection selected linux_taskbar_window_count "" badge_position=1
./dist/wwc-tools --selection export linux_taskbar_window_count "" badge_position=1
```

`selected` prints enabled component ids. `export` prints the standalone
selection JSON. It handles [GVariant string escapes](https://docs.gtk.org/glib/gvariant-text-format.html),
including Unicode and control characters. Missing or extra arguments return
status 2; diagnostics go to stderr while stdout is reserved for the array.

## Logging

- The extension emits prefixed, level-tagged lines to the GNOME Shell journal
  (`journalctl --user -o cat /usr/bin/gnome-shell`); verbose/debug output is
  suppressed below the active level so normal runs stay quiet.
- Bash and Rust helpers write timestamped logs under the repository-root
  `.log/` directory (git-ignored runtime artifacts), routed through
  `lib/logging.sh` and `src/logging.rs`.

## Tests

```bash
node --test tests/*.mjs
cargo test --locked
bash tests/test_install.sh
python3 tests/check_component_contract.py
python3 tests/check_menu_cli_parity.py
```

The installer test uses an isolated home directory and mocked session commands
to verify complete, repeatable deployment without changing the live desktop.
JavaScript regression tests cover window discovery, monitor and workspace
scope, badge positioning, resizing, and overlay cleanup. Installer checks also
verify the compiled schema's default font size and custom size overrides.

The follow-up source review passed 35 JavaScript tests, 11 Rust tests, and 195
installer checks locally, plus `cargo fmt --check`,
`cargo clippy --locked --all-targets -- -D warnings`, shell/JavaScript syntax
checks, and strict schema compilation. The added preferences checks use GI
substitutes and create no GUI windows. Installer regressions cover invalid
commands without side effects, config/export consistency, literal selections,
failed settings reads, and the target-user receipt route under simulated sudo.

On a fresh Ubuntu 24.04.5 VM, installation and repeated installation succeeded
with the packaged Cargo 1.75. The VM passed 30 JavaScript tests, 8 Rust tests,
and 82 installer checks. Screenshots confirmed 18px badges in both orientations
on Ubuntu Dock and Dash to Panel 74, correct current/all-workspace counts,
threshold changes, and the preferences dialog. Runtime testing used GNOME 46
on X11; other declared Shell versions and Wayland were not exercised in that VM.

## Ubuntu VM installer verification

Live Ubuntu 24.04.5 / GNOME 46 X11 verification covered repeat installation,
menu apply/cancel, three-window badges, current-workspace filtering from three
to two, and live all-workspace counting. The badge uses one GNOME-compatible
text shadow. With multiple windows open in a disposable VM, verify live style
refreshes produce no unsupported-shadow warnings:

```bash
MT_STACK_VM_TEST=1 bash tests/check_vm_badges.sh
```

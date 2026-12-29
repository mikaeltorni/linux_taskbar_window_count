# Linux Taskbar Window Count Instructions

This repository owns the `workspace-window-count@local` GNOME Shell extension
and its installer integration.
Keep window-count badge implementation in this repo rather than in
linux_configuration_setup.

## Clean Installation Compatibility

The `linux-configuration` skill owns the clean-install and root-optional
installer rules; they are not restated here. Repository-specific installer
facts:

Verify the clean-install path with tests or structural validation before
committing.

## GNOME Shell extension reload

Editing `workspace-window-count@local` extension files requires deploying them
and reloading GNOME Shell before finishing so the live panel loads the new
code. Follow the `linux-configuration` skill: on X11, always run
`"$HOME/.local/bin/gnome-shell-reload"` (plays the audible warning beeps before
requesting an in-place restart; pre-approved without asking first); on Wayland,
report that logout/login is required. Never skip the reload after deploying
extension edits and never bypass the warning script.

## Installer performance

- On targeted updates, use the owner's detection checks to confirm the
  window-count extension and `wwc-tools`
  are current before reuse. Run setup and recheck missing, stale or uncertain
  prerequisites. Honor explicit updates and reinstalls. Skip unrelated installers.
- Build compatible Rust targets together with one `cargo build --locked`
  per workspace and profile. Let Cargo schedule jobs and reuse its cache.
  Show progress and lock waits on stderr. Keep machine-readable stdout clean.
  Measure link-time optimization costs before changing release settings.
- Check clean, repeated and overlapping installs in isolation. Inspect shared
  build directories and final artifacts. Verify that failed detection or builds
  cannot report stale outputs as successful updates.

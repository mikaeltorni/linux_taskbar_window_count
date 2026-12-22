#!/usr/bin/env bash
# install.sh - Install and customize the Linux Taskbar Window Count extension.
#
# Deploys the workspace-window-count@local GNOME Shell extension into the target
# user's local extensions directory, compiles its GSettings schema, and enables
# it. This core deploy always runs so the window-count badge works no matter
# which optional components are selected. Each customizable behavior (badge
# position, the minimum window-count threshold, current-vs-all-workspace
# counting, and badge colors/size) is a selectable component routed through the
# repository-local component runtime, so a clean install reproduces the
# built-in behavior while every part stays fully customizable.
#
# Usage:
#   bash install.sh                   # interactive component menu (TTY), else defaults
#   bash install.sh --default         # core + every default-on component, no prompts
#   bash install.sh --all             # core + every component, no prompts
#   bash install.sh --select a,b,c    # core + only the listed component ids
#   bash install.sh --reconfigure a,b,c # re-apply the listed component settings
#   bash install.sh --config NAME     # load installation_configs/NAME.json
#   bash install.sh --auth            # accept the setup chain's auth flag
#   bash install.sh --uninstall a,b,c # reset the listed settings, no core deploy
#   bash install.sh --list-components # machine-readable component list (no deploy)
#   bash install.sh --list-configurable-components # no nested screens (empty)
#   bash install.sh --list-select-configure-components # no nested screens (empty)
#   bash install.sh --list-component-config-values # no nested values (empty)
#   bash install.sh --configure-component ID # report no nested screen (status 2)
#   bash install.sh --detect          # component receipt state (no deploy)
#   bash install.sh --export-selection # resolved selection JSON (no deploy)
#   bash install.sh --help            # usage
# The master install chain may invoke this under sudo; SUDO_USER is targeted.

set -euo pipefail

TARGET_USER="${SUDO_USER:-$USER}"
TARGET_UID="$(id -u "$TARGET_USER")"
TARGET_HOME="$(getent passwd "$TARGET_USER" | cut -d: -f6)"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RUNTIME_DIR="/run/user/$TARGET_UID"
USER_BUS="unix:path=${RUNTIME_DIR}/bus"
DISPLAY_VAL="${DISPLAY:-:0}"
TWC_EXTENSION_UUID="workspace-window-count@local"
EXTENSION_SRC="$SCRIPT_DIR/workspace-window-count@local"
EXTENSION_DST="${TARGET_HOME}/.local/share/gnome-shell/extensions/$TWC_EXTENSION_UUID"
TWC_SCHEMA_ID="org.gnome.shell.extensions.workspace-window-count"
TWC_ENABLED_EXTENSIONS_SCHEMA="org.gnome.shell"
TWC_ENABLED_EXTENSIONS_KEY="enabled-extensions"
export TARGET_USER TARGET_UID TARGET_HOME SCRIPT_DIR RUNTIME_DIR USER_BUS \
  DISPLAY_VAL TWC_EXTENSION_UUID EXTENSION_SRC EXTENSION_DST TWC_SCHEMA_ID \
  TWC_ENABLED_EXTENSIONS_SCHEMA TWC_ENABLED_EXTENSIONS_KEY

# TWC_ENV_VARS - repo-owned environment variables that get an already-exists
# notice on mutating installer runs.
TWC_ENV_VARS="TWC_BIN TWC_RUST_IMAGE TWC_LOG_DIR TWC_INSTALL_LOG TWC_LOG_COMPONENT TWC_COUNT_THRESHOLD TWC_COUNT_ALL_WORKSPACES TWC_BADGE_POSITION TWC_BADGE_TEXT_COLOR TWC_BADGE_BACKGROUND_COLOR TWC_BADGE_FONT_SIZE TWC_SCHEMA_DIR TWC_EXTENSION_UUID TWC_SCHEMA_ID"

# twc_env_notice VAR - Print a notice when a repo-owned environment variable is
# already present in the current (exported) environment, a shell rc file, or
# /etc/environment, so a silent override is never surprising. Sets
# TWC_ENV_FOUND=1 when anything was found.
twc_env_notice() {
  local var="$1" rc value
  value="$(printenv "$var" 2>/dev/null || true)"
  if [ -n "$value" ]; then
    printf 'Notice: %s already exists in the current environment (%s) - the installer will honor it\n' "$var" "$value" >&2
    TWC_ENV_FOUND=1
  fi
  for rc in "$TARGET_HOME/.bashrc" "$TARGET_HOME/.profile" "$TARGET_HOME/.zshrc" /etc/environment; do
    if [ -f "$rc" ] && grep -qE "^[[:space:]]*(export[[:space:]]+)?$var=" "$rc"; then
      value="$(grep -E "^[[:space:]]*(export[[:space:]]+)?$var=" "$rc" | tail -n1 | cut -d= -f2-)"
      printf 'Notice: %s already exists in %s (%s) - the installer will keep/honor the environment value\n' "$var" "$rc" "$value" >&2
      TWC_ENV_FOUND=1
    fi
  done
}
# twc_env_notice_all - Print the already-exists notices for every repo-owned
# variable; when one is already present, also probe the systemd user
# environment once. Called by lib/component_runtime.sh only on mutating
# invocations, after argument validation, so read-only queries stay
# side-effect free.
twc_env_notice_all() {
  local var value sysenv
  TWC_ENV_FOUND=0
  for var in $TWC_ENV_VARS; do
    twc_env_notice "$var"
  done
  if [ "$TWC_ENV_FOUND" -eq 1 ] && command -v systemctl >/dev/null 2>&1; then
    sysenv="$(systemctl --user show-environment 2>/dev/null || true)"
    for var in $TWC_ENV_VARS; do
      value="$(printf '%s\n' "$sysenv" | grep -E "^$var=" | tail -n1 | cut -d= -f2- || true)"
      if [ -n "$value" ]; then
        printf 'Notice: %s already exists in the systemd user environment (%s) - the installer will keep/honor it\n' "$var" "$value" >&2
      fi
    done
  fi
}

source "$SCRIPT_DIR/lib/logging.sh"
source "$SCRIPT_DIR/lib/wwc_bin.sh"

# msg: Print a highlighted progress message to stdout and mirror it to the
# centralized installer log. Defined before setup helpers load so this
# logging-aware version is used throughout.
# Arguments: $* - the message text to display.
# Returns: 0 always.
msg() {
  printf "\n==> %s\n" "$*"
  wwc_log INFO "$*"
}

source "$SCRIPT_DIR/lib/window_count_setup.sh"
source "$SCRIPT_DIR/installer/components.sh"
source "$SCRIPT_DIR/lib/component_arguments.sh"
source "$SCRIPT_DIR/lib/component_runtime.sh"

# The public runtime owns the one complete parse and operation dispatch.
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
  component_main "$@"
fi

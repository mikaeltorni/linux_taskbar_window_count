#!/usr/bin/env bash
# Install, configure or uninstall the taskbar window-count GNOME extension.
#
# The installer itself is the Rust program in src/. This script only finds or
# builds it, and answers plain read-only queries on a checkout without a build.
#
#   bash install.sh          # choose components, or install the defaults without a terminal
#   bash install.sh --help   # every option
#
# Under sudo, the desktop of SUDO_USER is configured.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# helper_is_fresh: Check that dist/wwc-tools is newer than everything built into it.
# Parameters: none.
# Returns: 0 when the existing build can be used.
helper_is_fresh() {
  local bin="$SCRIPT_DIR/dist/wwc-tools" path
  local -a inputs=()
  [[ -x "$bin" ]] || return 1
  for path in src installer Cargo.toml Cargo.lock; do
    [[ ! -e "$SCRIPT_DIR/$path" ]] || inputs+=("$SCRIPT_DIR/$path")
  done
  [[ -z "$(find "${inputs[@]}" -newer "$bin" -print -quit)" ]]
}

# detect_from_receipts: Print each component's installed state without the helper.
# Parameters: none.
# Returns: 0, or non-zero when the target user cannot be resolved.
detect_from_receipts() {
  local user="${SUDO_USER:-$USER}" home receipts id
  home="$(getent passwd "$user" | cut -d: -f6)" || return 1
  if [[ -n "${ISC_RECEIPT_DIR:-}" ]]; then
    receipts="$ISC_RECEIPT_DIR"
  elif [[ "$(id -u)" == "$(id -u "$user")" ]]; then
    receipts="${XDG_STATE_HOME:-$home/.local/state}/isc/receipts"
  else
    receipts="$home/.local/state/isc/receipts"
  fi
  while IFS=$'\t' read -r id _; do
    if [[ -f "$receipts/linux_taskbar_window_count/$id" ]]; then
      printf '%s\tinstalled\n' "$id"
    else
      printf '%s\tabsent\n' "$id"
    fi
  done <"$SCRIPT_DIR/installer/components.tsv"
}

# answer_without_helper: Answer a lone read-only query so discovery never builds.
# Parameters: $@ - installer arguments.
# Returns: 0 when answered, 1 when the helper is needed.
answer_without_helper() {
  [[ "${1:-}" != --auth ]] || shift
  (( $# == 1 )) || return 1
  case "$1" in
    --list-components) cat "$SCRIPT_DIR/installer/components.tsv" ;;
    --list-configurable-components|--list-select-configure-components|--list-component-config-values) ;;
    --export-selection) cat "$SCRIPT_DIR/installer/default_selection.json" ;;
    --detect) detect_from_receipts ;;
    --help|-h)
      cat "$SCRIPT_DIR/installer/help.txt"
      sed 's/^/  /' "$SCRIPT_DIR/installer/components.tsv"
      ;;
    *) return 1 ;;
  esac
}

if [[ -z "${TWC_BIN:-}" || ! -x "$TWC_BIN" ]]; then
  if helper_is_fresh; then
    TWC_BIN="$SCRIPT_DIR/dist/wwc-tools"
  elif answer_without_helper "$@"; then
    exit 0
  else
    TWC_BIN="$(bash "$SCRIPT_DIR/scripts/build_wwc_tools.sh" --print)"
  fi
fi
exec "$TWC_BIN" --installer "$SCRIPT_DIR" "$@"

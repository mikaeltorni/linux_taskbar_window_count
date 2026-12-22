#!/usr/bin/env bash
# Command and menu parsing for the taskbar window-count installer.
#
# These functions only turn raw text into the _TWC_REQUEST_*, _TWC_MENU_* and
# _TWC_PARSED_* globals. lib/component_runtime.sh validates and runs requests.

# Convert one raw comma/whitespace selection without glob expansion.
# Parameters: $1 - raw IDs. Returns: zero and _TWC_PARSED_IDS, or two for malformed spelling.
_wwc_parse_ids() {
  printf 'raw_ids=%s\n' "$1" >&2
  local raw="$1" id
  _TWC_PARSED_IDS=()
  if [[ "$raw" == ,* || "$raw" == *, || "$raw" =~ ,[[:space:]]*, ]]; then
    printf 'ERROR: malformed component list\n2\n' >&2; return 2
  fi
  raw="${raw//,/ }"
  raw="${raw//$'\n'/ }"
  IFS=$' \t' read -r -a _TWC_PARSED_IDS <<< "$raw"
  for id in "${_TWC_PARSED_IDS[@]}"; do
    if [[ ! "$id" =~ ^[A-Za-z0-9][A-Za-z0-9_.:-]*$ ]]; then
      printf 'ERROR: malformed component identifier: %s\n2\n' "$id" >&2; return 2
    fi
  done
  printf 'ids=%s status=0\n' "${_TWC_PARSED_IDS[*]}" >&2
  return 0
}

# Normalize a local config filename, preserving the documented optional suffix.
# Parameters: $1 - raw config name. Returns: zero and _TWC_PARSED_CONFIG, or two for invalid local spelling.
_wwc_parse_config_name() {
  printf 'raw_name=%s\n' "$1" >&2
  local name="${1:-default.json}"
  if [[ "$name" == */* || "$name" == *..* ]]; then
    printf 'ERROR: config must name a local installation_configs file\n2\n' >&2; return 2
  fi
  [[ "$name" == *.json ]] || name+=.json
  _TWC_PARSED_CONFIG="$name"
  printf 'name=%s status=0\n' "$name" >&2
  return 0
}

# Parse the complete command before returning ready selector/config/auth/ID values.
# Parameters: $@ - raw installer arguments. Returns: zero and _TWC_REQUEST_* globals, or two for malformed syntax.
_wwc_parse_arguments() {
  printf 'arguments=%s\n' "$*" >&2
  local action=auto config=default.json explicit=0 auth=0 token value ids="" mode_seen=0
  while (( $# )); do
    token="$1"; shift
    case "$token" in
      --auth) auth=1; continue ;;
      --config|--select|--reconfigure|--uninstall|--configure-component)
        if (( $# == 0 )) || [[ "$1" == -* ]]; then
          printf 'ERROR: %s requires an explicit operand\n2\n' "$token" >&2; return 2
        fi
        value="$1"; shift ;;
      --config=*|--select=*|--reconfigure=*|--uninstall=*|--configure-component=*)
        value="${token#*=}"; token="${token%%=*}" ;;
      --default|--all|--help|-h|--list-components|--list-configurable-components|--list-select-configure-components|--list-component-config-values|--detect|--export-selection)
        value="" ;;
      *) printf 'ERROR: unknown argument: %s\n2\n' "$token" >&2; return 2 ;;
    esac
    if [[ "$token" == --config ]]; then
      if (( explicit )); then printf 'ERROR: duplicate config option\n2\n' >&2; return 2; fi
      _wwc_parse_config_name "$value" || { printf '2\n' >&2; return 2; }
      config="$_TWC_PARSED_CONFIG"; explicit=1
      continue
    fi
    if (( mode_seen )); then printf 'ERROR: conflicting installer actions\n2\n' >&2; return 2; fi
    mode_seen=1
    case "$token" in
      --select|--reconfigure) action=select; ids="$value" ;;
      --uninstall) action=uninstall; ids="$value" ;;
      --default) action=default ;;
      --all) action=all ;;
      -h) action=--help ;;
      *) action="$token"; ids="$value" ;;
    esac
    if [[ "$token" == --configure-component && ( -z "$value" || "$value" == *[,$' \t\n']* ) ]]; then
      printf 'ERROR: configure-component needs exactly one identifier\n2\n' >&2; return 2
    fi
  done
  _wwc_parse_ids "$ids" || { printf '2\n' >&2; return 2; }
  _TWC_REQUEST_ACTION="$action"; _TWC_REQUEST_CONFIG="$config"
  _TWC_REQUEST_EXPLICIT="$explicit"; _TWC_REQUEST_AUTH="$auth"
  _TWC_REQUEST_IDS=("${_TWC_PARSED_IDS[@]}")
  printf 'action=%s config=%s explicit=%s auth=%s ids=%s status=0\n' "$action" "$config" "$explicit" "$auth" "${_TWC_REQUEST_IDS[*]}" >&2
  return 0
}

# Parse one independent terminal request, including cancellation and empty install selection.
# Parameters: none. Returns: zero with the parsed _TWC_MENU_* values, or two for malformed input.
_wwc_parse_menu_request() {
  printf 'parameters=none\n' >&2
  local selected removed
  _TWC_MENU_ACTION=apply
  _TWC_MENU_APPLY=(); _TWC_MENU_REMOVE=()
  if ! read -r -p 'IDs to install or reconfigure [Enter defaults, - none, q cancels]: ' selected; then
    _TWC_MENU_ACTION=cancel
  elif [[ "$selected" == q ]]; then
    _TWC_MENU_ACTION=cancel
  else
    if [[ -z "$selected" ]]; then
      _TWC_MENU_ACTION=apply-defaults
    elif [[ "$selected" != - ]]; then
      _wwc_parse_ids "$selected" || { printf '2\n' >&2; return 2; }
      _TWC_MENU_APPLY=("${_TWC_PARSED_IDS[@]}")
    fi
    if ! read -r -p 'IDs to uninstall [Enter for none]: ' removed; then
      _TWC_MENU_ACTION=cancel
    else
      _wwc_parse_ids "$removed" || { printf '2\n' >&2; return 2; }
      _TWC_MENU_REMOVE=("${_TWC_PARSED_IDS[@]}")
    fi
  fi
  printf 'action=%s apply=%s remove=%s status=0\n' "$_TWC_MENU_ACTION" "${_TWC_MENU_APPLY[*]}" "${_TWC_MENU_REMOVE[*]}" >&2
  return 0
}

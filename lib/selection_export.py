"""Export an installer selection before the native helper has been built."""

import argparse
import json
import sys


FLAG_FIELDS = ("favorite", "on", "startup", "sticky", "uninstall", "workspace")


def parse_arguments(arguments):
    """Parse the installer-provided export operands.

    Parameters: arguments - repository name, config path, and manifest defaults.
    Returns: the repository name, config path, and integer defaults by component.
    """
    print(f"arguments={arguments}", file=sys.stderr)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("repo")
    parser.add_argument("config_path")
    parser.add_argument("defaults", nargs="+")
    args = parser.parse_args(arguments)
    defaults = {
        component: int(value)
        for component, value in (entry.rsplit("=", 1) for entry in args.defaults)
    }
    result = (args.repo, args.config_path, defaults)
    print(result, file=sys.stderr)
    return result


def flag_value(value):
    """Normalize a saved component flag to a JSON integer.

    Parameters: value - flag read from the configuration document.
    Returns: zero or one.
    """
    print(f"value={value!r}", file=sys.stderr)
    if value in (1, "1", "true", "on"):
        result = 1
    elif value in (0, None, "", "0", "false", "off"):
        result = 0
    else:
        raise ValueError(f"unsupported flag value {value!r}; use 0 or 1")
    print(result, file=sys.stderr)
    return result


def reject_non_json_constant(token):
    """Reject the nonstandard numeric constants accepted by Python's decoder.

    Parameters: token - literal NaN or infinity token found in the document.
    Returns: no value because the token is rejected.
    """
    print(f"token={token}", file=sys.stderr)
    raise ValueError(f"unsupported JSON constant: {token}")


def resolve_components(config_path, defaults):
    """Normalize known component selections using the Window Count config format.

    Parameters: config_path - optional saved selection file; defaults - manifest defaults.
    Returns: component fields keyed by component identifier.
    """
    print(f"config_path={config_path!r}, defaults={defaults}", file=sys.stderr)
    config = {}
    if config_path:
        with open(config_path, encoding="utf-8") as stream:
            document = json.load(stream, parse_constant=reject_non_json_constant)
        if not isinstance(document, dict):
            raise ValueError("installation config must be an object")
        config = document.get("components", {})
        if not isinstance(config, dict):
            raise ValueError("installation config 'components' must be an object")
        unknown = sorted(config.keys() - defaults.keys())
        if unknown:
            raise ValueError(f"unknown component id(s): {', '.join(unknown)}")

    components = {}
    for component, default_on in defaults.items():
        values = config.get(component, {})
        if not isinstance(values, dict):
            raise ValueError(f"installation config for {component!r} must be an object")
        normalized = {"config_value": str(values.get("config_value", ""))}
        for field in FLAG_FIELDS:
            fallback = default_on if field == "on" and not config_path else 0
            try:
                normalized[field] = flag_value(values.get(field, fallback))
            except ValueError as error:
                raise ValueError(f"{component}.{field}: {error}") from error
        components[component] = normalized
    print(components, file=sys.stderr)
    return components


if __name__ == "__main__":
    try:
        repo, config_path, defaults = parse_arguments(sys.argv[1:])
        components = resolve_components(config_path, defaults)
    except (OSError, ValueError) as error:
        print(f"ERROR: invalid installation config: {error}", file=sys.stderr)
        sys.exit(1)
    print(json.dumps({
        "components": components,
        "repo": repo,
        "schema_version": 1,
        "scope": "standalone",
    }, indent=2))

//! Parse the public installer options and component lists.

use super::Failure;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Query {
    Help,
    List,
    Nested,
    Detect,
    Export,
    ConfigureScreen,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    Auto,
    Default,
    All,
    Select,
    Uninstall,
    Query(Query),
}

#[derive(Debug, PartialEq)]
pub struct Request {
    pub action: Action,
    pub config: String,
    pub explicit_config: bool,
    pub ids: Vec<String>,
}

/// Split a comma- or space-separated component list.
/// Parameters: raw - list as typed by the user.
/// Returns: well-formed IDs in input order or a usage failure.
pub fn parse_ids(raw: &str) -> Result<Vec<String>, Failure> {
    let parts: Vec<&str> = raw.split(',').collect();
    let inner_blank = parts.len() > 2
        && parts[1..parts.len() - 1]
            .iter()
            .any(|part| part.chars().all(char::is_whitespace));
    if raw.starts_with(',') || raw.ends_with(',') || inner_blank {
        return Err(Failure::usage("malformed component list"));
    }
    let ids: Vec<String> = raw
        .split([',', '\n', ' ', '\t'])
        .filter(|id| !id.is_empty())
        .map(str::to_string)
        .collect();
    for id in &ids {
        let valid = id.starts_with(|ch: char| ch.is_ascii_alphanumeric())
            && id
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || "_.:-".contains(ch));
        if !valid {
            return Err(Failure::usage(format!(
                "malformed component identifier: {id}"
            )));
        }
    }
    Ok(ids)
}

/// Normalize a saved configuration name.
/// Parameters: value - name with or without its extension; empty means default.
/// Returns: local JSON file name or a usage failure for a path.
fn parse_config_name(value: &str) -> Result<String, Failure> {
    let name = if value.is_empty() {
        "default.json"
    } else {
        value
    };
    if name.contains('/') || name.contains("..") {
        return Err(Failure::usage(
            "config must name a local installation_configs file",
        ));
    }
    Ok(if name.ends_with(".json") {
        name.into()
    } else {
        format!("{name}.json")
    })
}

/// Match an option that takes a value.
/// Parameters: option - option name without its value.
/// Returns: its action, None for `--config`, or no match.
fn valued_option(option: &str) -> Option<Option<Action>> {
    Some(match option {
        "--config" => None,
        "--select" | "--reconfigure" => Some(Action::Select),
        "--uninstall" => Some(Action::Uninstall),
        "--configure-component" => Some(Action::Query(Query::ConfigureScreen)),
        _ => return None,
    })
}

/// Match an option without a value.
/// Parameters: option - complete option token.
/// Returns: its action or no match.
fn plain_option(option: &str) -> Option<Action> {
    Some(match option {
        "--default" => Action::Default,
        "--all" => Action::All,
        "--help" | "-h" => Action::Query(Query::Help),
        "--list-components" => Action::Query(Query::List),
        "--list-configurable-components"
        | "--list-select-configure-components"
        | "--list-component-config-values" => Action::Query(Query::Nested),
        "--detect" => Action::Query(Query::Detect),
        "--export-selection" => Action::Query(Query::Export),
        _ => return None,
    })
}

/// Parse one complete installer command.
/// Parameters: args - operands given to `install.sh`.
/// Returns: normalized request or a usage failure.
pub fn parse(args: &[String]) -> Result<Request, Failure> {
    let mut action = None;
    let mut config = None;
    let mut raw_ids = String::new();
    let mut rest = args.iter();
    while let Some(token) = rest.next() {
        if token == "--auth" {
            continue; // Compatibility flag passed by the setup chain.
        }
        let (requested, value) = if let Some(plain) = plain_option(token) {
            (Some(plain), String::new())
        } else if let Some(valued) = valued_option(token) {
            match rest.next() {
                Some(value) if !value.starts_with('-') => (valued, value.clone()),
                _ => {
                    return Err(Failure::usage(format!(
                        "{token} requires an explicit operand"
                    )))
                }
            }
        } else {
            token
                .split_once('=')
                .and_then(|(name, value)| Some((valued_option(name)?, value.to_string())))
                .ok_or_else(|| Failure::usage(format!("unknown argument: {token}")))?
        };
        let Some(requested) = requested else {
            if config.is_some() {
                return Err(Failure::usage("duplicate config option"));
            }
            config = Some(parse_config_name(&value)?);
            continue;
        };
        if action.is_some() {
            return Err(Failure::usage("conflicting installer actions"));
        }
        if requested == Action::Query(Query::ConfigureScreen)
            && (value.is_empty() || value.contains([',', ' ', '\t', '\n']))
        {
            return Err(Failure::usage(
                "configure-component needs exactly one identifier",
            ));
        }
        action = Some(requested);
        raw_ids = value;
    }
    Ok(Request {
        action: action.unwrap_or(Action::Auto),
        explicit_config: config.is_some(),
        config: config.unwrap_or_else(|| "default.json".into()),
        ids: parse_ids(&raw_ids)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parse whitespace-free operands.
    /// Parameters: args - installer operands.
    /// Returns: parsed request or its status and message.
    fn request(args: &[&str]) -> Result<Request, (i32, String)> {
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        parse(&args).map_err(|failure| (failure.status, failure.message))
    }

    /// Accept every documented form with its normalized values.
    /// Parameters: none.
    /// Returns: None.
    #[test]
    fn accepts_documented_forms() {
        assert_eq!(request(&[]).unwrap().action, Action::Auto);
        let parsed = request(&["--config=minimal", "--auth", "--select", "a,b c\nd"]).unwrap();
        assert_eq!(parsed.action, Action::Select);
        assert_eq!(
            (parsed.config.as_str(), parsed.explicit_config),
            ("minimal.json", true)
        );
        assert_eq!(parsed.ids, ["a", "b", "c", "d"]);
        assert_eq!(
            request(&["--uninstall="]).unwrap().ids,
            Vec::<String>::new()
        );
        assert_eq!(request(&["-h"]).unwrap().action, Action::Query(Query::Help));
    }

    /// Reject malformed commands with the public usage status.
    /// Parameters: none.
    /// Returns: None.
    #[test]
    fn rejects_malformed_commands() {
        for (args, message) in [
            (vec!["--select"], "--select requires an explicit operand"),
            (
                vec!["--select", "--all"],
                "--select requires an explicit operand",
            ),
            (vec!["--detect=x"], "unknown argument: --detect=x"),
            (vec!["--all", "--detect"], "conflicting installer actions"),
            (
                vec!["--config", "a", "--config", "b"],
                "duplicate config option",
            ),
            (
                vec!["--config", "../a"],
                "config must name a local installation_configs file",
            ),
            (vec!["--select", "a, ,b"], "malformed component list"),
            (vec!["--select", ",a"], "malformed component list"),
            (vec!["--select", "*"], "malformed component identifier: *"),
            (
                vec!["--configure-component="],
                "configure-component needs exactly one identifier",
            ),
        ] {
            assert_eq!(request(&args), Err((2, message.to_string())), "{args:?}");
        }
    }
}

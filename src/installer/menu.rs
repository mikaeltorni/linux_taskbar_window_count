//! Ask which components to install and uninstall.

use super::{arguments::parse_ids, manifest, Failure};
use std::io::{self, BufRead, Write};

pub enum Choice {
    Cancel,
    Apply {
        /// Explicit IDs, or none to use the saved defaults.
        install: Option<Vec<String>>,
        remove: Vec<String>,
    },
}

/// Prompt for one complete line.
/// Parameters: prompt - text shown on standard error.
/// Returns: line without surrounding blanks, or none at end of input.
fn ask(prompt: &str) -> Option<String> {
    eprint!("{prompt}");
    let _ = io::stderr().flush();
    let mut line = Vec::new();
    io::stdin().lock().read_until(b'\n', &mut line).ok()?;
    if line.pop() != Some(b'\n') {
        return None;
    }
    let line = String::from_utf8_lossy(&line).into_owned();
    Some(line.trim_matches([' ', '\t']).to_string())
}

/// Show the components and read the user's choice.
/// Parameters: config - configuration file supplying the defaults.
/// Returns: requested changes, cancellation, or a malformed-list failure.
pub fn prompt(config: &str) -> Result<Choice, Failure> {
    println!("Taskbar window-count components:");
    for component in manifest::components() {
        println!("  {:<20} {}", component.id, component.label);
    }
    println!("Default selection uses {config}.");
    let Some(reply) = ask("IDs to install or reconfigure [Enter defaults, - none, q cancels]: ")
    else {
        return Ok(Choice::Cancel);
    };
    let install = match reply.as_str() {
        "q" => return Ok(Choice::Cancel),
        "" => None,
        "-" => Some(Vec::new()),
        ids => Some(parse_ids(ids)?),
    };
    let Some(reply) = ask("IDs to uninstall [Enter for none]: ") else {
        return Ok(Choice::Cancel);
    };
    Ok(Choice::Apply {
        install,
        remove: parse_ids(&reply)?,
    })
}

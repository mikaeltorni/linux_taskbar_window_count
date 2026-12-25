//! Component installer behind `install.sh`.

mod arguments;
mod extension;
mod manifest;
mod menu;
mod notices;
mod receipts;
mod target;

use crate::{logging, selection};
use arguments::{Action, Query, Request};
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use target::Target;

const REPO: &str = "linux_taskbar_window_count";
const HELP: &str = include_str!("../../installer/help.txt");

/// Message and exit status for a rejected or failed command.
#[derive(Debug)]
pub struct Failure {
    status: i32,
    message: String,
}

impl Failure {
    /// Describe an invalid command.
    /// Parameters: message - diagnostic without its prefix.
    /// Returns: failure with status 2.
    fn usage(message: impl Into<String>) -> Self {
        Self {
            status: 2,
            message: message.into(),
        }
    }

    /// Describe a failed operation.
    /// Parameters: message - diagnostic without its prefix.
    /// Returns: failure with status 1.
    fn error(message: impl Into<String>) -> Self {
        Self {
            status: 1,
            message: message.into(),
        }
    }
}

/// Checkout and desktop user of one mutating run.
pub struct Session<'a> {
    root: &'a Path,
    target: &'a Target,
}

impl Session<'_> {
    /// Append a line to the installer log.
    /// Parameters: level - severity; message - log text.
    /// Returns: None.
    fn log(&self, level: &str, message: &str) {
        logging::install(self.root, level, message);
    }

    /// Show progress and record it in the installer log.
    /// Parameters: message - progress text.
    /// Returns: None.
    fn message(&self, message: &str) {
        println!("\n==> {message}");
        let _ = io::stdout().flush();
        let level = if message.starts_with("WARN") {
            "WARNING"
        } else {
            "INFO"
        };
        self.log(level, message);
    }

    /// Apply component settings in manifest order and record their receipts.
    /// Parameters: ids - validated component IDs.
    /// Returns: None.
    fn install(&self, ids: &[String]) {
        for component in manifest::components() {
            if ids.iter().any(|id| id == component.id) {
                self.message(&format!(
                    "[{REPO}] Installing component: {} ({})",
                    component.label, component.id
                ));
                extension::configure(self, component.id);
                receipts::mark(self, component.id);
            }
        }
    }

    /// Reset components in reverse manifest order and clear their receipts.
    /// Parameters: ids - validated component IDs.
    /// Returns: None.
    fn uninstall(&self, ids: &[String]) {
        for component in manifest::components().iter().rev() {
            if ids.iter().any(|id| id == component.id) {
                extension::reset(self, component.id);
                receipts::clear(self.target, component.id);
            }
        }
    }

    /// Apply a complete selection; a removal alone leaves the core untouched.
    /// Parameters: install - IDs to apply; remove - IDs to reset first.
    /// Returns: success, or a validation or deployment failure.
    fn apply(&self, install: &[String], remove: &[String]) -> Result<(), Failure> {
        manifest::require_known(install)?;
        manifest::require_known(remove)?;
        if !install.is_empty() || remove.is_empty() {
            self.message("=== Linux Taskbar Window Count Setup ===");
            extension::install(self)?;
            self.message("Configuring window-count badge options");
        }
        self.uninstall(remove);
        self.install(install);
        Ok(())
    }
}

/// Locate a saved configuration.
/// Parameters: root - checkout; name - local JSON file name.
/// Returns: existing file path or a failure.
fn config_path(root: &Path, name: &str) -> Result<String, Failure> {
    let path: PathBuf = root.join("installation_configs").join(name);
    if !path.is_file() {
        return Err(Failure::error(format!(
            "installation config was not found: {}",
            path.display()
        )));
    }
    Ok(path.display().to_string())
}

/// Describe an unusable saved configuration.
/// Parameters: error - selection resolver diagnostic.
/// Returns: failure with status 1.
fn invalid_config(error: String) -> Failure {
    Failure::error(format!("invalid installation config: {error}"))
}

/// Answer a read-only request.
/// Parameters: root - checkout; request - parsed command; query - requested information.
/// Returns: success or the query's failure.
fn answer(root: &Path, request: &Request, query: Query) -> Result<(), Failure> {
    match query {
        Query::Nested => {}
        Query::List => print!("{}", manifest::LISTING),
        Query::Help => {
            print!("{HELP}");
            manifest::LISTING
                .lines()
                .for_each(|line| println!("  {line}"));
        }
        Query::ConfigureScreen => {
            return Err(Failure::usage(
                "this installer has no nested component configuration screens",
            ))
        }
        Query::Detect => {
            let target = Target::resolve()?;
            for component in manifest::components() {
                let state = if receipts::exists(&target, component.id) {
                    "installed"
                } else {
                    "absent"
                };
                println!("{}\t{state}", component.id);
            }
        }
        Query::Export => {
            let path = if request.explicit_config {
                config_path(root, &request.config)?
            } else {
                String::new()
            };
            let document = selection::export_json(REPO, &path, &manifest::defaults())
                .map_err(invalid_config)?;
            println!("{document}");
        }
    }
    Ok(())
}

/// Carry out a parsed request.
/// Parameters: root - checkout; request - parsed command.
/// Returns: success or the first failure.
fn dispatch(root: &Path, request: &Request) -> Result<(), Failure> {
    manifest::require_known(&request.ids)?;
    if let Action::Query(query) = request.action {
        return answer(root, request, query);
    }
    let target = Target::resolve()?;
    let session = Session {
        root,
        target: &target,
    };
    notices::print(&target);
    let saved = || {
        let path = config_path(root, &request.config)?;
        selection::enabled_ids(&path, &manifest::defaults()).map_err(invalid_config)
    };
    match request.action {
        Action::Uninstall => {
            session.uninstall(&request.ids);
            Ok(())
        }
        Action::Default | Action::All => {
            let ids: Vec<String> = manifest::components()
                .iter()
                .filter(|component| request.action == Action::All || component.default_on)
                .map(|component| component.id.to_string())
                .collect();
            session.apply(&ids, &[])
        }
        Action::Auto if io::stdin().is_terminal() && io::stdout().is_terminal() => {
            match menu::prompt(&request.config)? {
                menu::Choice::Cancel => {
                    session.message("Selection cancelled — nothing changed.");
                    Ok(())
                }
                menu::Choice::Apply { install, remove } => {
                    let defaults = saved()?;
                    session.apply(&install.unwrap_or(defaults), &remove)
                }
            }
        }
        Action::Auto => session.apply(&saved()?, &[]),
        Action::Select | Action::Query(_) => session.apply(&request.ids, &[]),
    }
}

/// Run one installer command.
/// Parameters: root - checkout path; args - operands given to `install.sh`.
/// Returns: public exit status.
pub fn run(root: &str, args: &[String]) -> i32 {
    let result = arguments::parse(args).and_then(|request| dispatch(Path::new(root), &request));
    match result {
        Ok(()) => 0,
        Err(failure) => {
            eprintln!("ERROR: {}", failure.message);
            failure.status
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Keep the file `install.sh` prints before a build equal to the real export.
    /// Parameters: none.
    /// Returns: None.
    #[test]
    fn default_selection_file_matches_the_export() {
        let document = selection::export_json(REPO, "", &manifest::defaults()).unwrap();
        assert_eq!(
            format!("{document}\n"),
            include_str!("../../installer/default_selection.json")
        );
    }
}

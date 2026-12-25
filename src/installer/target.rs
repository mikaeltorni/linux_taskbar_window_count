//! Resolve the desktop user and run commands as that user.

use super::Failure;
use std::env;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub struct Target {
    user: String,
    uid: String,
    pub home: PathBuf,
    is_caller: bool,
}

/// Read a non-empty environment variable.
/// Parameters: name - variable name.
/// Returns: its value, or none when unset or empty.
pub fn variable(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

/// Capture one successful command's trimmed output.
/// Parameters: program - executable name; args - its operands.
/// Returns: standard output, or none when the command fails.
fn capture(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program)
        .args(args)
        .stderr(Stdio::inherit())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_string();
    output.status.success().then_some(text)
}

impl Target {
    /// Find the user whose desktop is installed to; sudo installs for its caller.
    /// Parameters: none.
    /// Returns: target account or a failure when it cannot be resolved.
    pub fn resolve() -> Result<Self, Failure> {
        let user = variable("SUDO_USER")
            .or_else(|| variable("USER"))
            .ok_or_else(|| Failure::error("USER is not set"))?;
        let missing = || Failure::error(format!("could not resolve the account of {user}"));
        let uid = capture("id", &["-u", &user]).ok_or_else(missing)?;
        let entry = capture("getent", &["passwd", &user]).ok_or_else(missing)?;
        let home = entry
            .split(':')
            .nth(5)
            .filter(|home| !home.is_empty())
            .ok_or_else(missing)?;
        let is_caller = capture("id", &["-u"]).ok_or_else(missing)? == uid;
        Ok(Self {
            home: home.into(),
            is_caller,
            uid,
            user,
        })
    }

    /// Prepare a command in the target user's desktop session.
    /// Parameters: program - executable name; args - its operands.
    /// Returns: command that drops from sudo to the target user when needed.
    pub fn command(&self, program: &str, args: &[&str]) -> Command {
        let runtime = format!("/run/user/{}", self.uid);
        let session = [
            ("HOME", self.home.display().to_string()),
            ("USER", self.user.clone()),
            ("LOGNAME", self.user.clone()),
            (
                "DBUS_SESSION_BUS_ADDRESS",
                format!("unix:path={runtime}/bus"),
            ),
            ("XDG_RUNTIME_DIR", runtime),
            (
                "DISPLAY",
                variable("DISPLAY").unwrap_or_else(|| ":0".into()),
            ),
        ];
        let mut command;
        if self.is_caller {
            command = Command::new(program);
            command.envs(session);
        } else {
            command = Command::new("sudo");
            command.args(["-H", "-u", &self.user, "env"]);
            command.args(
                session
                    .iter()
                    .map(|(name, value)| format!("{name}={value}")),
            );
            command.arg(program);
        }
        command.args(args);
        command
    }

    /// Run a command with its diagnostics visible.
    /// Parameters: program - executable name; args - its operands.
    /// Returns: whether it succeeded.
    pub fn run(&self, program: &str, args: &[&str]) -> bool {
        self.command(program, args)
            .status()
            .is_ok_and(|status| status.success())
    }

    /// Run a command without showing any output.
    /// Parameters: program - executable name; args - its operands.
    /// Returns: standard output when it succeeded.
    pub fn quiet(&self, program: &str, args: &[&str]) -> Option<String> {
        let output = self
            .command(program, args)
            .stderr(Stdio::null())
            .output()
            .ok()?;
        output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
    }

    /// Locate the target user's receipts.
    /// Parameters: repo - owner name.
    /// Returns: receipt directory.
    pub fn receipt_directory(&self, repo: &str) -> PathBuf {
        if let Some(directory) = variable("ISC_RECEIPT_DIR") {
            return PathBuf::from(directory).join(repo);
        }
        variable("XDG_STATE_HOME")
            .filter(|_| self.is_caller)
            .map_or_else(|| self.home.join(".local/state"), PathBuf::from)
            .join("isc/receipts")
            .join(repo)
    }
}

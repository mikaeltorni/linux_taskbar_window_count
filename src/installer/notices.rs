//! Report preset environment variables that change what the installer does.

use super::target::{variable, Target};
use std::fs;
use std::process::{Command, Stdio};

const VARIABLES: [&str; 14] = [
    "TWC_BIN",
    "TWC_RUST_IMAGE",
    "TWC_LOG_DIR",
    "TWC_INSTALL_LOG",
    "TWC_LOG_COMPONENT",
    "TWC_COUNT_THRESHOLD",
    "TWC_COUNT_ALL_WORKSPACES",
    "TWC_BADGE_POSITION",
    "TWC_BADGE_TEXT_COLOR",
    "TWC_BADGE_BACKGROUND_COLOR",
    "TWC_BADGE_FONT_SIZE",
    "TWC_SCHEMA_DIR",
    "TWC_EXTENSION_UUID",
    "TWC_SCHEMA_ID",
];

/// Find a variable's last assignment in shell-style text.
/// Parameters: text - file contents; name - variable name.
/// Returns: raw assigned text, if any.
fn assignment<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    text.lines().rev().find_map(|line| {
        let line = line.trim_start();
        let line = match line.strip_prefix("export") {
            Some(rest) if rest.starts_with(char::is_whitespace) => rest.trim_start(),
            _ => line,
        };
        line.strip_prefix(name)?.strip_prefix('=')
    })
}

/// Print a notice for every preset variable so an override is never surprising.
/// Parameters: target - desktop user whose shell files are checked.
/// Returns: None.
pub fn print(target: &Target) {
    let mut paths: Vec<_> = [".bashrc", ".profile", ".zshrc"]
        .iter()
        .map(|name| target.home.join(name))
        .collect();
    paths.push("/etc/environment".into());
    let files: Vec<_> = paths
        .iter()
        .filter_map(|path| Some((path, fs::read(path).ok()?)))
        .map(|(path, bytes)| (path, String::from_utf8_lossy(&bytes).into_owned()))
        .collect();
    let mut found = false;
    for name in VARIABLES {
        if let Some(value) = variable(name) {
            eprintln!("Notice: {name} already exists in the current environment ({value}) - the installer will honor it");
            found = true;
        }
        for (path, text) in &files {
            if let Some(value) = assignment(text, name) {
                eprintln!("Notice: {name} already exists in {} ({value}) - the installer will keep/honor the environment value", path.display());
                found = true;
            }
        }
    }
    if !found {
        return;
    }
    let Ok(output) = Command::new("systemctl")
        .args(["--user", "show-environment"])
        .stderr(Stdio::null())
        .output()
    else {
        return;
    };
    let text = String::from_utf8_lossy(&output.stdout);
    for name in VARIABLES {
        if let Some(value) = assignment(&text, name).filter(|value| !value.is_empty()) {
            eprintln!("Notice: {name} already exists in the systemd user environment ({value}) - the installer will keep/honor it");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::assignment;

    /// Match real assignments only and prefer the last one.
    /// Parameters: none.
    /// Returns: None.
    #[test]
    fn finds_the_last_assignment() {
        let text = "TWC_BIN=a\n  export  TWC_BIN=b=c\n# TWC_BIN=d\nTWC_BINARY=e\nexportTWC_BIN=f\n";
        assert_eq!(assignment(text, "TWC_BIN"), Some("b=c"));
        assert_eq!(assignment(text, "TWC_LOG_DIR"), None);
    }
}

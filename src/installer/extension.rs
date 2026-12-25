//! Deploy the GNOME Shell extension and write its settings.

use super::{target::variable, Failure, Session};
use crate::gsettings_strv::{append_strv, format_strv};
use std::fs;
use std::path::{Path, PathBuf};

const UUID: &str = "workspace-window-count@local";
const SCHEMA: &str = "org.gnome.shell.extensions.workspace-window-count";

/// Locate the deployed extension.
/// Parameters: session - installer context.
/// Returns: extension directory in the target user's home.
fn destination(session: &Session) -> PathBuf {
    session
        .target
        .home
        .join(".local/share/gnome-shell/extensions")
        .join(UUID)
}

/// Copy a directory's own files as the target user.
/// Parameters: session - installer context; source - input directory; destination - output directory.
/// Returns: success or a failure when a directory or file cannot be written.
fn copy_files(session: &Session, source: &Path, destination: &Path) -> Result<(), Failure> {
    let destination = destination.display().to_string();
    let failed = || Failure::error(format!("could not deploy files to {destination}"));
    let mut files: Vec<String> = fs::read_dir(source)
        .map_err(|error| Failure::error(format!("{}: {error}", source.display())))?
        .flatten()
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .map(|path| path.display().to_string())
        .collect();
    files.sort();
    if !session.target.run("mkdir", &["-p", &destination]) {
        return Err(failed());
    }
    if files.is_empty() {
        return Ok(());
    }
    let mut args = vec!["-t", destination.as_str()];
    args.extend(files.iter().map(String::as_str));
    if !session.target.run("cp", &args) {
        return Err(failed());
    }
    Ok(())
}

/// Compile the deployed schema; the extension has defaults when this fails.
/// Parameters: session - installer context; schemas - deployed schema directory.
/// Returns: None.
fn compile_schemas(session: &Session, schemas: &Path) {
    let schemas = schemas.display().to_string();
    match session
        .target
        .command("glib-compile-schemas", &[&schemas])
        .status()
    {
        Ok(status) if status.success() => {}
        // Running as the user directly reports a missing program; env and sudo use 127.
        Err(_) => session
            .message("WARN: glib-compile-schemas not found; extension will use built-in defaults."),
        Ok(status) if status.code() == Some(127) => session
            .message("WARN: glib-compile-schemas not found; extension will use built-in defaults."),
        Ok(_) => session.message(
            "WARN: schema compile failed; extension will use built-in defaults until recompiled.",
        ),
    }
}

/// Add the extension to GNOME's enabled list while preserving existing entries.
/// Parameters: session - installer context.
/// Returns: whether the list was read and written.
fn enable(session: &Session) -> bool {
    let list = ["org.gnome.shell", "enabled-extensions"];
    let Some(current) = session
        .target
        .quiet("gsettings", &["get", list[0], list[1]])
    else {
        return false;
    };
    let updated = format_strv(&append_strv(Some(&current), UUID));
    session
        .target
        .run("gsettings", &["set", list[0], list[1], &updated])
}

/// Deploy and enable the extension core.
/// Parameters: session - installer context.
/// Returns: success or a failure when files cannot be deployed.
pub fn install(session: &Session) -> Result<(), Failure> {
    session.message("Deploying workspace-window-count@local GNOME Shell extension");
    let source = session.root.join(UUID);
    let destination = destination(session);
    if source.is_dir() {
        copy_files(session, &source, &destination)?;
        if source.join("schemas").is_dir() {
            let schemas = destination.join("schemas");
            copy_files(session, &source.join("schemas"), &schemas)?;
            compile_schemas(session, &schemas);
        }
    } else {
        session.message(&format!(
            "WARN: workspace-window-count@local source not found at {}; skipping.",
            source.display()
        ));
    }
    if !enable(session) {
        session.message("WARN: Could not update GNOME enabled-extensions; deploy completed but the extension may need to be enabled manually.");
    }
    session.message(&format!(
        "  Extension deployed to {} and enabled",
        destination.display()
    ));
    Ok(())
}

/// Prepare `gsettings` operands for the deployed schema.
/// Parameters: session - installer context; operation - get, set or reset; operands - key and value.
/// Returns: complete operands.
fn schema_args(session: &Session, operation: &str, operands: &[&str]) -> Vec<String> {
    let schemas = destination(session).join("schemas").display().to_string();
    ["--schemadir", &schemas, operation, SCHEMA]
        .iter()
        .chain(operands)
        .map(|operand| operand.to_string())
        .collect()
}

/// Write one setting; failure warns because the schema default still applies.
/// Parameters: session - installer context; key - setting name; value - GVariant text.
/// Returns: None.
fn set(session: &Session, key: &str, value: &str) {
    let args = schema_args(session, "set", &[key, value]);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    if session.target.run("gsettings", &args) {
        session.log("INFO", &format!("Set {SCHEMA} {key}"));
    } else {
        session.message(&format!(
            "WARN: could not set {key}; it will use the schema default until applied."
        ));
    }
}

/// Apply one component's settings from the environment or their defaults.
/// Parameters: session - installer context; id - component ID.
/// Returns: None.
pub fn configure(session: &Session, id: &str) {
    let option = |name: &str, default: &str| variable(name).unwrap_or_else(|| default.into());
    match id {
        "badge_position" => {
            let value = option("TWC_BADGE_POSITION", "bottom-right");
            session.message(&format!("Setting badge position: {value}"));
            set(session, "badge-position", &format!("'{value}'"));
        }
        "count_threshold" => {
            let value = option("TWC_COUNT_THRESHOLD", "2");
            session.message(&format!("Setting minimum window count threshold: {value}"));
            set(session, "count-threshold", &value);
        }
        "workspace_scope" => {
            let value = option("TWC_COUNT_ALL_WORKSPACES", "false");
            session.message(&format!("Setting count-all-workspaces: {value}"));
            set(session, "count-all-workspaces", &value);
        }
        "badge_appearance" => {
            let text = option("TWC_BADGE_TEXT_COLOR", "#ffffff");
            let background = option("TWC_BADGE_BACKGROUND_COLOR", "transparent");
            let size = option("TWC_BADGE_FONT_SIZE", "18");
            session.message(&format!(
                "Setting badge appearance (text={text} bg={background} size={size})"
            ));
            set(session, "badge-text-color", &format!("'{text}'"));
            set(
                session,
                "badge-background-color",
                &format!("'{background}'"),
            );
            set(session, "badge-font-size", &size);
        }
        other => unreachable!("component {other} has no settings"),
    }
}

/// Reset one component's settings to their schema defaults.
/// Parameters: session - installer context; id - component ID.
/// Returns: None.
pub fn reset(session: &Session, id: &str) {
    let (message, keys): (&str, &[&str]) = match id {
        "badge_position" => ("Resetting badge-position to default", &["badge-position"]),
        "count_threshold" => ("Resetting count-threshold to default", &["count-threshold"]),
        "workspace_scope" => (
            "Resetting count-all-workspaces to default",
            &["count-all-workspaces"],
        ),
        "badge_appearance" => (
            "Resetting badge appearance to defaults",
            &[
                "badge-text-color",
                "badge-background-color",
                "badge-font-size",
            ],
        ),
        other => unreachable!("component {other} has no settings"),
    };
    session.message(message);
    let quiet = |operation: &str, key: &str| {
        let args = schema_args(session, operation, &[key]);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        session.target.quiet("gsettings", &args).is_some()
    };
    let present = quiet("get", "badge-position");
    for key in keys {
        if present {
            quiet("reset", key);
        } else {
            session.message(&format!(
                "Extension schema not installed; skipping reset of {key}"
            ));
        }
    }
}

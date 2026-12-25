//! Record which components were installed.

use super::{target::Target, Session, REPO};
use crate::logging;
use std::io::Write;
use std::process::Stdio;

/// Check one component's receipt.
/// Parameters: target - desktop user; id - component ID.
/// Returns: whether it is recorded as installed.
pub fn exists(target: &Target, id: &str) -> bool {
    target.receipt_directory(REPO).join(id).is_file()
}

/// Write a timestamped receipt as the target user; failure only warns in the log.
/// Parameters: session - installer context; id - component ID.
/// Returns: None.
pub fn mark(session: &Session, id: &str) {
    let directory = session.target.receipt_directory(REPO);
    let file = directory.join(id).display().to_string();
    let created = session
        .target
        .quiet("mkdir", &["-p", &directory.display().to_string()])
        .is_some();
    if !(created && write(session, &file)) {
        session.log(
            "WARNING",
            &format!("Could not write component receipt {file}"),
        );
    }
}

/// Pipe the current UTC time into a receipt file.
/// Parameters: session - installer context; file - receipt path.
/// Returns: whether the target user's write succeeded.
fn write(session: &Session, file: &str) -> bool {
    let Ok(mut child) = session
        .target
        .command("tee", &[file])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    let stamp = format!("{}Z\n", logging::utc_time());
    let sent = child
        .stdin
        .take()
        .is_some_and(|mut stdin| stdin.write_all(stamp.as_bytes()).is_ok());
    child.wait().is_ok_and(|status| status.success()) && sent
}

/// Remove one component's receipt as the target user.
/// Parameters: target - desktop user; id - component ID.
/// Returns: None.
pub fn clear(target: &Target, id: &str) {
    let file = target.receipt_directory(REPO).join(id);
    target.quiet("rm", &["-f", &file.display().to_string()]);
}

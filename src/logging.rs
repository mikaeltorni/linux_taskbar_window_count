//! Centralized file logging for `wwc-tools`.
//!
//! Writes best-effort records under the repository `.log/` directory (or
//! `TWC_LOG_DIR`) so helper stdout stays reserved for the
//! installer contract. Logging never aborts the program.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

static LOG_FILE: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Resolve the repository root (parent of `src/` / `Cargo.toml` / `install.sh`).
fn repo_root() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if manifest.join("install.sh").is_file() || manifest.join("Cargo.toml").is_file() {
        return manifest;
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

/// Configure the file sink under `.log/gsettings_strv.log` (idempotent).
pub fn init() {
    let mut guard = LOG_FILE.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_some() {
        return;
    }
    let dir = std::env::var("TWC_LOG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| repo_root().join(".log"));
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    *guard = Some(dir.join("gsettings_strv.log"));
}

fn write_line(level: &str, message: &str) {
    init();
    let path = {
        let guard = LOG_FILE.lock().unwrap_or_else(|e| e.into_inner());
        guard.clone()
    };
    let Some(path) = path else {
        return;
    };
    let ts = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let line = format!("{ts} {level} [gsettings_strv] {message}\n");
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = file.write_all(line.as_bytes());
    }
}

/// Log an informational action-path message.
pub fn info(message: impl AsRef<str>) {
    write_line("INFO", message.as_ref());
}

/// Log a warning that does not abort the caller.
pub fn warn(message: impl AsRef<str>) {
    write_line("WARN", message.as_ref());
}

/// Log an error condition (caller still decides the process exit code).
pub fn error(message: impl AsRef<str>) {
    write_line("ERROR", message.as_ref());
}

/// Log a debug/trace detail for diagnostics.
pub fn debug(message: impl AsRef<str>) {
    write_line("DEBUG", message.as_ref());
}

/// Format the current UTC time without a zone suffix.
/// Parameters: none.
/// Returns: `YYYY-MM-DDTHH:MM:SS`.
pub fn utc_time() -> String {
    let seconds = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    format_utc(seconds)
}

/// Convert Unix seconds to a civil UTC time.
/// Parameters: seconds - time since the Unix epoch.
/// Returns: `YYYY-MM-DDTHH:MM:SS`.
fn format_utc(seconds: u64) -> String {
    // Count days in 400-year eras that start on 1 March, so leap days come last.
    let days = seconds / 86_400 + 719_468;
    let era_day = days % 146_097;
    let era_year = (era_day - era_day / 1_460 + era_day / 36_524 - era_day / 146_096) / 365;
    let year_day = era_day - (365 * era_year + era_year / 4 - era_year / 100);
    let shifted_month = (5 * year_day + 2) / 153;
    let day = year_day - (153 * shifted_month + 2) / 5 + 1;
    let month = (shifted_month + 2) % 12 + 1;
    let year = days / 146_097 * 400 + era_year + u64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}",
        seconds / 3_600 % 24,
        seconds / 60 % 60,
        seconds % 60
    )
}

/// Append one line to the installer log shared with `lib/logging.sh`; failures are ignored.
/// Parameters: root - checkout; level - severity; message - log text.
/// Returns: None.
pub fn install(root: &Path, level: &str, message: &str) {
    let set = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
    let directory = set("TWC_LOG_DIR").map_or_else(|| root.join(".log"), PathBuf::from);
    let path = set("TWC_INSTALL_LOG").map_or_else(|| directory.join("install.log"), PathBuf::from);
    if fs::create_dir_all(&directory).is_err() {
        return;
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{}+0000 [{level}] {message}", utc_time());
    }
}

#[cfg(test)]
mod tests {
    use super::format_utc;

    /// Convert leap days, century years and year ends.
    /// Parameters: none.
    /// Returns: None.
    #[test]
    fn formats_civil_dates() {
        assert_eq!(format_utc(0), "1970-01-01T00:00:00");
        assert_eq!(format_utc(951_782_400), "2000-02-29T00:00:00");
        assert_eq!(format_utc(1_735_689_599), "2024-12-31T23:59:59");
        assert_eq!(format_utc(4_107_542_400), "2100-03-01T00:00:00");
    }
}

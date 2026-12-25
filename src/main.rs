//! `wwc-tools` — installer-facing helpers for workspace-window-count.
//!
//! Usage (matches the former `lib/gsettings_strv.py` contract):
//!
//! ```text
//! CURRENT="@as ['one']" wwc-tools two
//! # -> ['one', 'two']
//! ```
//!
//! `install.sh` runs the whole installer as `wwc-tools --installer ROOT [ARGS]`.

mod gsettings_strv;
mod installer;
mod logging;
mod selection;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--selection") {
        std::process::exit(selection::run(&args[1..]));
    }
    if args.len() >= 2 && args[0] == "--installer" {
        std::process::exit(installer::run(&args[1], &args[2..]));
    }
    std::process::exit(gsettings_strv::run_cli());
}

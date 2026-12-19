//! # Mountain::Binary::Initialize::CLIQuery: pre-boot CLI queries
//!
//! ## Contract
//!
//! - `Handle() -> Option<i32>`: prints `Mountain <CARGO_PKG_VERSION>` for
//!   `-V`/`--version`, prints the usage summary for `-h`/`--help`, and returns
//!   `Some(0)`; returns `None` when neither flag appears.
//! - `MUST` not exit the process: the caller decides whether to exit on
//!   `Some`.
//!
//! ## Limits
//!
//! - Scans arguments in order and answers the first query flag only.
//! - `Implementation detail:` `USAGE` is read only by `Handle`.

/// Usage text printed for `-h`/`--help`.
const USAGE:&str = "\
Mountain - the Code Editor Land editor host

USAGE:
    Mountain [OPTIONS] [FOLDER]...

OPTIONS:
    -F, --folder <PATH>     Open PATH as a workspace folder (repeatable)
    -h, --help              Print this help and exit
    -V, --version           Print the version and exit

ARGS:
    <FOLDER>                A directory to open (drag-and-drop style)
    <FILE.code-workspace>   A workspace file to open

ENVIRONMENT:
    Open                    Platform-separated list of folders to open
";

/// Answer `--version`/`-V` and `--help`/`-h` before the Tauri event loop
/// starts. Returns the process exit code when a query flag was matched, or
/// `None` when boot should continue. Never exits the process itself.
pub fn Handle() -> Option<i32> {
	for Argument in std::env::args().skip(1) {
		match Argument.as_str() {
			"-V" | "--version" => {
				println!("Mountain {}", env!("CARGO_PKG_VERSION"));

				return Some(0);
			},

			"-h" | "--help" => {
				print!("{USAGE}");

				return Some(0);
			},

			_ => {},
		}
	}

	None
}

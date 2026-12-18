//! # Mountain::Binary::Initialize::CLIQuery
//!
//! ## What this is
//!
//! Terminal-level CLI queries answered before Tauri starts: `--version` / `-V`
//! prints `Mountain <CARGO_PKG_VERSION>` and `--help` / `-h` prints the flag
//! summary. `Handle` returns the exit code to use, or `None` when no query
//! flag was given and boot should continue.
//!
//! ## What it refuses
//!
//! - Any other argument: `None` (never exits the process for ordinary boot
//!   flags such as `--folder` or a workspace path).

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
/// starts. Returns the process exit code when a query flag was matched.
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

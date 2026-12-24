//! # LibraryMountain::IPC::WindServiceHandlers::Native::ExternalTerminal::Defaults_From::Fn: Defaults_From
//!

use serde_json::{Value, json};

use Common::Probe::Terminal;

/// Builds the `{ windows, linux, osx }` defaults from environment probes.
pub fn Fn(
	ComSpec:Option<&str>,

	Terminal:Option<&str>,

	Has_ITerm:bool,
) -> Value {
	let Windows = ComSpec
		.map(str::trim)
		.filter(|Value| !Value.is_empty())
		.unwrap_or(Terminal::Command::DefaultWindowsCommand::Const);

	json!({ "linux": Terminal
		.map(str::trim)
		.filter(|Value| !Value.is_empty())
		.unwrap_or(Terminal::Command::DefaultLinuxCommand::Const), "osx": (if Has_ITerm { Terminal::Mac::ITermApp::Const } else { Terminal::Mac::TerminalApp::Const }), "windows": Windows })
}

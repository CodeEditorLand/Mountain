//! # LibraryMountain::IPC::WindServiceHandlers::Native::ExternalTerminal::Route::Fn: Route
//!

/// Dispatches one `externalTerminal:*` command, or `None` when unknown.
pub fn Fn(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {
	if Command != "externalTerminal:getDefaultTerminalForPlatforms" {
		return None;
	}

	let ComSpec = std::env::var(Terminal::Command::ComSpecVariable::Const).ok();

	let TerminalCommand =
		std::env::var(Terminal::Command::TerminalVariable::Const).ok();

	Some(Ok(super::Defaults_From::Fn(
		ComSpec.as_deref(),
		TerminalCommand.as_deref(),
		Terminal::Mac::ITermProbes::Const
			.iter()
			.any(|Path| std::path::Path::new(Path).exists()),
	)))
}

use serde_json::{Value, json};

use Common::Probe::Terminal;

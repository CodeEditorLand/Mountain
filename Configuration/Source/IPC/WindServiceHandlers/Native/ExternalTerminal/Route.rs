//! # LibraryMountain::IPC::WindServiceHandlers::Native::ExternalTerminal::Route::Fn: dispatches one `externalTerminal:*` command, or `None` when unknown

/// Dispatches one `externalTerminal:*` command, or `None` when unknown.
pub fn Fn(
	Command: &str,

	_Arguments: &[Value],
) -> Option<Result<Value, String>> {
	if Command != "externalTerminal:getDefaultTerminalForPlatforms" {
		return None;
	}

	let ComSpec = Hosted::Environment::Read::String(
		Terminal::Command::ComSpecVariable::Const,
	);

	let TerminalCommand = Hosted::Environment::Read::String(
		Terminal::Command::TerminalVariable::Const,
	);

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

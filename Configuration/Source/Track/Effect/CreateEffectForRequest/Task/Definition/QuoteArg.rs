//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Definition::QuoteArg: shell argument quoter
//!
//! ## Contract
//!
//! - `Fn(&str) -> String`: best-effort quoting for a shell command line.
//!
//! ## Limits
//!
//! - Windows `cmd.exe` escaping of embedded quotes is not exact.

/// Best-effort argument quoting for a shell command line.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fn(
	Arg:&str,
) -> String {

	if Arg.is_empty() {
		return "\"\"".to_string();
	}

	if Arg.chars().any(|Character| {
		Character.is_whitespace()

			|| matches!(
				Character,

				'"' | '\'' | '&' | '|' | '<' | '>' | '^' | '%'
			)
	}) {
		format!("\"{}\"", Arg.replace('"', "\\\""))
	} else {
		Arg.to_string()
	}
}

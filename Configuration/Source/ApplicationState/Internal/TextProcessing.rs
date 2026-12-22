//! # LibraryMountain::ApplicationState::Internal::TextProcessing: line splitting and EOL detection
//!
//! ## Contract
//!
//! - `Fn(<TextContent>) -> (Vec<String>, String)`: splits `<TextContent>` on
//!   CRLF when any `\r\n` is present, otherwise on LF, and returns the lines
//!   with the detected EOL string.
//!
//! ## Limits
//!
//! - Does not normalise mixed line endings: if any `\r\n` exists, bare `\n`
//!   occurrences stay inside the returned lines.
//! - Empty text yields one empty line and LF.

/// Splits `<TextContent>` into lines and returns them with the detected EOL.
///
/// EOL is `"\r\n"` when `<TextContent>` contains a CRLF sequence, otherwise
/// `"\n"`.
pub fn Fn(TextContent:&str) -> (Vec<String>, String) {

	let detected_eol = if TextContent.contains("\r\n") {
		dev_log!(
			"model",

			"[AnalyzeTextLinesAndEOL] Detected CRLF line endings"
		);

		"\r\n"
	} else {
		dev_log!("model", "[AnalyzeTextLinesAndEOL] Detected LF line endings");

		"\n"
	};

	let lines:Vec<String> =
		TextContent.split(detected_eol).map(String::from).collect();

	dev_log!(
		"model",

		"[AnalyzeTextLinesAndEOL] Analyzed {} lines with EOL: {:?}",

		lines.len(),

		detected_eol
	);

	(lines, detected_eol.to_string())
}

use crate::dev_log;

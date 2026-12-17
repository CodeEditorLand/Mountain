//! # Mountain::ApplicationState::Internal::TextProcessing::AnalyzeTextLinesAndEOL
//!
//! ## What this is
//!
//! Splits text into lines and detects its line ending: CRLF if `\r\n` is
//! present, LF otherwise, returning `(lines, eol)`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: empty text yields one empty line and LF.

/// Analyzes text content to determine its line endings and splits it into a
/// vector of lines.
/// # Arguments
/// * `TextContent` - The text content to analyze
/// # Returns
/// Tuple containing (`Vec<String>` of lines, String of detected EOL)
/// # Behavior
/// - Detects CRLF ("\r\n") or LF ("\n") line endings
/// - Splits text into lines vector using detected EOL
/// - Returns LF as default if text doesn't contain CRLF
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

//! # LibraryMountain::ApplicationState::Internal::TextProcessing: line splitting and EOL detection
//!
//! ## Contract
//!
//! - `Fn(<TextContent>) -> (Vec<String>, String)`: counts `\r\n`, lone `\r`
//!   and lone `\n` endings, chooses `"\r\n"` when more than half of the
//!   endings are CR-based and `"\n"` otherwise (LF when the text has no line
//!   ending), and splits on every line-ending form so mixed input is normalised
//!   to the chosen EOL.
//! - `MUST` match upstream `PieceTreeTextBufferBuilder` EOL selection and
//!   normalisation (`Dependency/Microsoft/Dependency/Editor/src/vs/editor/
//!   common/model/pieceTreeTextBuffer/pieceTreeTextBufferBuilder.ts:27-56`
//!   and `editor/test/common/model/textModel.test.ts:110-125`).
//!
//! ## Limits
//!
//! - Empty text yields one empty line and LF; a trailing line ending yields a
//!   trailing empty line (for example `"a\n"` -> `["a", ""]`).
//! - A UTF-8 BOM is not stripped here; callers own decode/BOM policy.

/// Splits `<TextContent>` into normalised lines and returns them with the
/// detected EOL.
pub fn Fn(TextContent:&str) -> (Vec<String>, String) {

	let bytes = TextContent.as_bytes();

	let mut crlf = 0usize;

	let mut cr = 0usize;

	let mut lf = 0usize;

	let mut index = 0usize;

	while index < bytes.len() {
		match bytes[index] {
			b'\r' => {
				if index + 1 < bytes.len() && bytes[index + 1] == b'\n' {
					crlf += 1;

					index += 2;

					continue;
				}

				cr += 1;
			},

			b'\n' => lf += 1,

			_ => {},
		}

		index += 1;
	}

	let total = cr + lf + crlf;

	let total_cr = cr + crlf;

	let detected_eol = if total == 0 {
		"\n"
	} else if total_cr > total / 2 {
		"\r\n"
	} else {
		"\n"
	};

	dev_log!(
		"model",

		"[AnalyzeTextLinesAndEOL] Detected EOL: {:?} (cr={} lf={} crlf={})",

		detected_eol,

		cr,

		lf,

		crlf
	);

	let mut lines:Vec<String> = Vec::new();

	let mut start = 0usize;

	let mut cursor = 0usize;

	while cursor < bytes.len() {
		match bytes[cursor] {
			b'\r' => {
				lines.push(TextContent[start..cursor].to_string());

				if cursor + 1 < bytes.len() && bytes[cursor + 1] == b'\n' {
					cursor += 2;
				} else {
					cursor += 1;
				}

				start = cursor;
			},

			b'\n' => {
				lines.push(TextContent[start..cursor].to_string());

				cursor += 1;

				start = cursor;
			},

			_ => {
				cursor += 1;
			},
		}
	}

	lines.push(TextContent[start..].to_string());

	dev_log!(
		"model",

		"[AnalyzeTextLinesAndEOL] Analyzed {} lines with EOL: {:?}",

		lines.len(),

		detected_eol
	);

	(lines, detected_eol.to_string())
}

use crate::dev_log;

//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Yaml: YAML lexer
//!
//! ## Contract
//!
//! - `Fn(Source, Sink)` tokenizes YAML: `#` comments (at a word start or after
//!   whitespace), double-quoted strings with escapes, single-quoted strings
//!   with `''` escapes, plain scalars (string-coloured), mapping keys (`key:`
//!   followed by whitespace/EOL/flow punctuation) as properties,
//!   `true`/`false`/`null`/`~`/`yes`/`no`/`on`/`off` as constants, numbers as
//!   numbers, block scalars (`|`/`>` with optional `+`/`-`/indent indicator) as
//!   string content up to the first non-blank line not indented deeper than the
//!   indicator line, `---`/`...` document markers and `%` directives as
//!   keywords, `&anchor`/`*alias` as types, `!tag` as a keyword, and flow
//!   punctuation `{ } [ ] , : - ?`.
//! - A plain scalar containing `#` without preceding whitespace (`foo#bar`)
//!   stays one scalar; a quoted key is emitted as a string (not a property).
//! - `MUST` advance by whole UTF-8 characters and never panic on incomplete or
//!   arbitrary Unicode input.

use super::{Scan, Sink::Sink, Theme::Scope};

/// Tokenizes `Source` as YAML.
pub fn Fn(Source:&str, Sink:&mut Sink) {
	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = 0usize;

	while Pos < Length {
		let Start = Pos;

		let Byte = Bytes[Pos];

		if Scan::IsWhitespaceByte(Byte) {
			let mut End = Pos + 1;

			while End < Length && Scan::IsWhitespaceByte(Bytes[End]) {
				End += 1;
			}

			Sink.PushScope(Scope::Default, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Comments start at the beginning of the source, after whitespace, or
		// at a word boundary.
		if Byte == b'#' && (Pos == 0 || Scan::IsWhitespaceByte(Bytes[Pos - 1]))
		{
			let End = Scan::LineEnd(Source, Pos);

			Sink.PushScope(Scope::Comment, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Double-quoted string.
		if Byte == b'"' {
			Pos = Scan::DelimitedEnd(
				Source,
				Pos,
				1,
				"\"",
				true,
				true,
				false,
				Scope::String,
				Sink,
			);

			continue;
		}

		// Single-quoted string (`''` is an escaped quote).
		if Byte == b'\'' {
			Pos = Scan::DelimitedEnd(
				Source,
				Pos,
				1,
				"'",
				true,
				false,
				true,
				Scope::String,
				Sink,
			);

			continue;
		}

		// Block scalars: `|` or `>` followed by optional chomping/indent
		// indicators and then only whitespace or a comment on the line.
		if Byte == b'|' || Byte == b'>' {
			if let Some(End) = BlockScalarEnd(Source, Pos) {
				Sink.PushScope(Scope::Operator, &Source[Start..Start + 1]);

				if End > Start + 1 {
					Sink.PushScope(Scope::String, &Source[Start + 1..End]);
				}

				Pos = End;

				continue;
			}
		}

		// Anchors and aliases (`&name`, `*name`) are type-coloured; tags
		// (`!tag`, `!!str`) are keyword-coloured.
		if Byte == b'&' || Byte == b'*' || Byte == b'!' {
			let mut End = Pos + 1;

			while End < Length
				&& (Bytes[End].is_ascii_alphanumeric()
					|| matches!(Bytes[End], b'_' | b'-' | b'!'))
			{
				End += 1;
			}

			let Scope_ =
				if Byte == b'!' { Scope::Keyword } else { Scope::Type };

			Sink.PushScope(Scope_, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Document markers at the start of a line.
		if Scan::AtLineStart(Source, Pos)
			&& (Scan::StartsWith(Source, Pos, "---")
				|| Scan::StartsWith(Source, Pos, "..."))
		{
			let After = Bytes.get(Pos + 3).copied();

			let Boundary = match After {
				None => true,

				Some(Next) => Scan::IsWhitespaceByte(Next) || Next == b'#',
			};

			if Boundary {
				Sink.PushScope(Scope::Keyword, &Source[Start..Start + 3]);

				Pos = Start + 3;

				continue;
			}
		}

		// `%YAML` / `%TAG` directives at the start of a line.
		if Byte == b'%' && Scan::AtLineStart(Source, Pos) {
			let End = Scan::LineEnd(Source, Pos);

			Sink.PushScope(Scope::Keyword, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Flow punctuation.
		if matches!(Byte, b'{' | b'}' | b'[' | b']' | b',') {
			Sink.PushScope(Scope::Punctuation, &Source[Start..Start + 1]);

			Pos = Start + 1;

			continue;
		}

		// Mapping colon.
		if Byte == b':' && IsMappingColon(Source, Pos) {
			Sink.PushScope(Scope::Punctuation, &Source[Start..Start + 1]);

			Pos = Start + 1;

			continue;
		}

		// Sequence dash / explicit key indicator when followed by whitespace
		// or the end of the line.
		if (Byte == b'-' || Byte == b'?')
			&& Bytes
				.get(Pos + 1)
				.is_none_or(|Next| Scan::IsWhitespaceByte(*Next))
		{
			Sink.PushScope(Scope::Punctuation, &Source[Start..Start + 1]);

			Pos = Start + 1;

			continue;
		}

		// Plain scalar / mapping key.
		let End = WordEnd(Source, Pos);

		if End > Start {
			let Word = &Source[Start..End];

			let IsKey = Scan::NextNonWhitespaceIndex(Source, End)
				.and_then(|Index| {
					if Source.as_bytes().get(Index) == Some(&b':') {
						Some(IsMappingColon(Source, Index))
					} else {
						None
					}
				})
				.unwrap_or(false);

			let Scope_ = if IsKey {
				Scope::Property
			} else if IsConstant(Word) {
				Scope::Constant
			} else if IsNumber(Word) {
				Scope::Number
			} else {
				Scope::String
			};

			Sink.PushScope(Scope_, Word);

			Pos = End;

			continue;
		}

		// Any other character: default.
		let End = Scan::NextBoundary(Source, Pos);

		Sink.PushScope(Scope::Default, &Source[Start..End]);

		Pos = End;
	}
}

/// Whether the `:` at `Index` is a mapping colon (followed by whitespace, end
/// of input or a flow indicator).
fn IsMappingColon(Source:&str, Index:usize) -> bool {
	match Source.as_bytes().get(Index + 1) {
		None => true,

		Some(Byte) => {
			Scan::IsWhitespaceByte(*Byte) || matches!(Byte, b',' | b']' | b'}')
		},
	}
}

/// End index of a plain scalar starting at `Start`.
fn WordEnd(Source:&str, Start:usize) -> usize {
	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = Start;

	while Pos < Length {
		let Byte = Bytes[Pos];

		if Scan::IsWhitespaceByte(Byte) {
			break;
		}

		if matches!(Byte, b',' | b'[' | b']' | b'{' | b'}') {
			break;
		}

		if Byte == b':' && IsMappingColon(Source, Pos) {
			break;
		}

		Pos = Scan::NextBoundary(Source, Pos);
	}

	Pos
}

/// Whether `Word` is a YAML boolean/null constant.
fn IsConstant(Word:&str) -> bool {
	matches!(
		Word.to_ascii_lowercase().as_str(),
		"true" | "false" | "null" | "~" | "yes" | "no" | "on" | "off"
	)
}

/// Whether `Word` parses as a decimal/float number.
fn IsNumber(Word:&str) -> bool {
	let First = Word.as_bytes().first().copied();

	let LooksNumeric = match First {
		Some(Byte) => {
			Byte.is_ascii_digit()
				|| Byte == b'-'
				|| Byte == b'+'
				|| Byte == b'.'
		},

		None => false,
	};

	LooksNumeric && Word.parse::<f64>().is_ok()
}

/// End index of a block scalar whose indicator (`|` or `>`) is at `Pos`, or
/// `None` when the indicator is not followed by a valid header.
fn BlockScalarEnd(Source:&str, Pos:usize) -> Option<usize> {
	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut After = Pos + 1;

	while After < Length && matches!(Bytes[After], b'-' | b'+' | b'0'..=b'9') {
		After += 1;
	}

	// The rest of the header line must be blank or a comment.
	let mut Header = After;

	while Header < Length && matches!(Bytes[Header], b' ' | b'\t') {
		Header += 1;
	}

	if Header < Length
		&& Bytes[Header] != b'\n'
		&& Bytes[Header] != b'\r'
		&& Bytes[Header] != b'#'
	{
		return None;
	}

	let LineStart = Scan::LineStartOf(Source, Pos);

	let ParentIndent = Scan::IndentOf(Source, LineStart);

	let FirstEnd = Scan::LineEnd(Source, After);

	let mut Cursor = if FirstEnd < Length { FirstEnd + 1 } else { Length };

	while Cursor < Length {
		let LineEnd = Scan::LineEnd(Source, Cursor);

		if Scan::IsBlankRange(Source, Cursor, LineEnd) {
			Cursor = if LineEnd < Length { LineEnd + 1 } else { Length };

			continue;
		}

		let Indent = Scan::IndentOf(Source, Cursor);

		if Indent > ParentIndent {
			Cursor = if LineEnd < Length { LineEnd + 1 } else { Length };

			continue;
		}

		break;
	}

	Some(Cursor)
}

//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::TOML: TOML lexer
//!
//! ## Contract
//!
//! - `Fn(Source, Sink)` tokenizes TOML: `#` comments, basic and literal strings
//!   (single-line and `"""`/`'''` multiline), numbers and dates (digit/sign-led
//!   runs including `_`, `.`, `:` and `-`), `true`/`false` constants,
//!   `inf`/`nan` as numbers, `[table]`/`[[array]]` headers at line start as
//!   type-coloured tokens, bare keys before `=` as properties, punctuation `[ ]
//!   { } , .` and `=` as an operator.
//! - A dotted key (`a.b = 1`) colours the final segment as a property; earlier
//!   segments are variables. Unknown bare words are variables.
//! - `MUST` advance by whole UTF-8 characters and never panic on incomplete or
//!   arbitrary Unicode input.

use super::{Scan, Sink::Sink, Theme::Scope};

/// Tokenizes `Source` as TOML.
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

		if Byte == b'#' {
			let End = Scan::LineEnd(Source, Pos);

			Sink.PushScope(Scope::Comment, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Multiline basic and literal strings.
		if Scan::StartsWith(Source, Pos, "\"\"\"") {
			Pos = Scan::DelimitedEnd(
				Source,

				Pos,

				3,

				"\"\"\"",

				true,

				true,

				false,

				Scope::String,

				Sink,
			);

			continue;
		}

		if Scan::StartsWith(Source, Pos, "'''") {
			Pos = Scan::DelimitedEnd(
				Source,

				Pos,

				3,

				"'''",

				true,

				false,

				false,

				Scope::String,

				Sink,
			);

			continue;
		}

		// Single-line basic string.
		if Byte == b'"' {
			Pos = Scan::DelimitedEnd(
				Source,

				Pos,

				1,

				"\"",

				false,

				true,

				false,

				Scope::String,

				Sink,
			);

			continue;
		}

		// Single-line literal string.
		if Byte == b'\'' {
			Pos = Scan::DelimitedEnd(
				Source,

				Pos,

				1,

				"'",

				false,

				false,

				false,

				Scope::String,

				Sink,
			);

			continue;
		}

		// Table / array-of-tables headers at the start of a line.
		if Byte == b'[' && Scan::AtLineStart(Source, Pos) {
			let Double = Bytes.get(Pos + 1) == Some(&b'[');

			let LineEnd = Scan::LineEnd(Source, Pos);

			let mut Cursor = Pos + if Double { 2 } else { 1 };

			let mut Found:Option<usize> = None;

			while Cursor < LineEnd {
				if Bytes[Cursor] == b']' {
					if Double {
						if Bytes.get(Cursor + 1) == Some(&b']') {
							Found = Some(Cursor + 2);

							break;
						}
					} else {
						Found = Some(Cursor + 1);

						break;
					}
				}

				Cursor += 1;
			}

			if let Some(End) = Found {
				Sink.PushScope(Scope::Type, &Source[Start..End]);

				Pos = End;

				continue;
			}
		}

		// Numbers and dates.
		if Byte.is_ascii_digit()

			|| ((Byte == b'+' || Byte == b'-')
				&& Bytes.get(Pos + 1).is_some_and(|Next| Next.is_ascii_digit()))

		{
			let mut End = Pos + 1;

			while End < Length
				&& (Bytes[End].is_ascii_alphanumeric()
					|| matches!(Bytes[End], b'_' | b'.' | b':' | b'+' | b'-'))

			{
				End += 1;
			}

			Sink.PushScope(Scope::Number, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Bare keys and bare words.
		if Byte.is_ascii_alphanumeric() || Byte == b'_' {
			let mut End = Pos + 1;

			while End < Length
				&& (Bytes[End].is_ascii_alphanumeric()
					|| Bytes[End] == b'_'
					|| Bytes[End] == b'-')

			{
				End += 1;
			}

			let Word = &Source[Start..End];

			let Scope_ = if Scan::NextNonWhitespace(Source, End) == Some(b'=') {
				Scope::Property
			} else if Word == "true" || Word == "false" {
				Scope::Constant
			} else if Word == "inf" || Word == "nan" {
				Scope::Number
			} else {
				Scope::Variable
			};

			Sink.PushScope(Scope_, Word);

			Pos = End;

			continue;
		}

		if Byte == b'=' {
			Sink.PushScope(Scope::Operator, &Source[Start..Start + 1]);

			Pos = Start + 1;

			continue;
		}

		if matches!(Byte, b'[' | b']' | b'{' | b'}' | b',' | b'.') {
			Sink.PushScope(Scope::Punctuation, &Source[Start..Start + 1]);

			Pos = Start + 1;

			continue;
		}

		// Any other character: default.
		let End = Scan::NextBoundary(Source, Pos);

		Sink.PushScope(Scope::Default, &Source[Start..End]);

		Pos = End;
	}
}

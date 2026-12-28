//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::JSON: JSON/JSONC lexer
//!
//! ## Contract
//!
//! - `Fn(Source, AllowComments, Sink)` tokenizes JSON (and JSONC when
//!   `AllowComments`): double-quoted strings with escapes, numbers
//!   (`-?digits(.digits)?([eE][+-]?digits)?`), `true`/`false`/`null` constants,
//!   punctuation `{ } [ ] , :`, and `//` / `/* */` comments only when
//!   `AllowComments` is set.
//! - A string followed (after optional whitespace) by `:` is a property key
//!   emitted as one `Property` token; any other string is emitted as
//!   `String`/`Escape` segments.
//! - Unknown identifiers, stray `/` in strict JSON and other stray characters
//!   are emitted as `Invalid` one character at a time; unterminated strings
//!   stop before a raw newline (or at EOF).
//! - `MUST` advance by whole UTF-8 characters and never panic on incomplete or
//!   arbitrary Unicode input.

use super::{Scan, Sink::Sink, Theme::Scope};

/// Tokenizes `Source` as JSON or JSONC.
pub fn Fn(Source:&str, AllowComments:bool, Sink:&mut Sink) {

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

		if AllowComments && Byte == b'/' {
			if Bytes.get(Pos + 1) == Some(&b'/') {
				let End = Scan::LineEnd(Source, Pos);

				Sink.PushScope(Scope::Comment, &Source[Start..End]);

				Pos = End;

				continue;
			}

			if Bytes.get(Pos + 1) == Some(&b'*') {
				let End = Scan::BlockCommentEnd(Source, Pos, "/*", "*/", false);

				Sink.PushScope(Scope::Comment, &Source[Start..End]);

				Pos = End;

				continue;
			}
		}

		if Byte == b'"' {
			let End = StringEnd(Source, Pos);

			let IsKey = Scan::NextNonWhitespace(Source, End) == Some(b':');

			if IsKey {
				Sink.PushScope(Scope::Property, &Source[Start..End]);

				Pos = End;
			} else {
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
			}

			continue;
		}

		if Byte == b'-' || Byte.is_ascii_digit() {
			let End = NumberEnd(Source, Pos);

			Sink.PushScope(Scope::Number, &Source[Start..End]);

			Pos = End;

			continue;
		}

		if Byte.is_ascii_alphabetic() || Byte == b'_' {
			let mut End = Pos + 1;

			while End < Length
				&& (Bytes[End].is_ascii_alphanumeric() || Bytes[End] == b'_')

			{
				End += 1;
			}

			let Word = &Source[Start..End];

			let Scope_ = if Word == "true" || Word == "false" || Word == "null"
			{
				Scope::Constant
			} else {
				Scope::Invalid
			};

			Sink.PushScope(Scope_, Word);

			Pos = End;

			continue;
		}

		if matches!(Byte, b'{' | b'}' | b'[' | b']' | b',' | b':') {
			Sink.PushScope(Scope::Punctuation, &Source[Start..Start + 1]);

			Pos = Start + 1;

			continue;
		}

		let End = Scan::NextBoundary(Source, Pos);

		Sink.PushScope(Scope::Invalid, &Source[Start..End]);

		Pos = End;
	}
}

/// End index of a JSON string starting at `Start` (the opening quote).
fn StringEnd(Source:&str, Start:usize) -> usize {

	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = Start + 1;

	while Pos < Length {
		let Byte = Bytes[Pos];

		if Byte == b'\\' {
			Pos += 1;

			if Pos < Length {
				Pos = Scan::NextBoundary(Source, Pos);
			}

			continue;
		}

		if Byte == b'"' {
			return Pos + 1;
		}

		if Byte == b'\n' || Byte == b'\r' {
			return Pos;
		}

		Pos = Scan::NextBoundary(Source, Pos);
	}

	Length
}

/// End index of a JSON number starting at `Start`.
fn NumberEnd(Source:&str, Start:usize) -> usize {

	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = Start;

	if Pos < Length && Bytes[Pos] == b'-' {
		Pos += 1;
	}

	while Pos < Length && Bytes[Pos].is_ascii_digit() {
		Pos += 1;
	}

	if Pos < Length && Bytes[Pos] == b'.' {
		Pos += 1;

		while Pos < Length && Bytes[Pos].is_ascii_digit() {
			Pos += 1;
		}
	}

	if Pos < Length && (Bytes[Pos] == b'e' || Bytes[Pos] == b'E') {
		let mut Cursor = Pos + 1;

		if Cursor < Length && (Bytes[Cursor] == b'+' || Bytes[Cursor] == b'-') {
			Cursor += 1;
		}

		if Cursor < Length && Bytes[Cursor].is_ascii_digit() {
			Pos = Cursor + 1;

			while Pos < Length && Bytes[Pos].is_ascii_digit() {
				Pos += 1;
			}
		}
	}

	Pos.max(Start + 1)
}

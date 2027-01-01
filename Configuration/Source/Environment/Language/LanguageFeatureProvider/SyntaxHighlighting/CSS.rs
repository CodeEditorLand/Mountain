//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::CSS: CSS/SCSS/LESS lexer
//!
//! ## Contract
//!
//! - `Fn(Source, LineComments, Sink)` tokenizes CSS (and SCSS/LESS when
//!   `LineComments` is set): `/* ... */` comments, optional `//` line comments,
//!   quoted strings with escapes, `@media`-style at-rules as keywords,
//!   `--custom-properties` as variables, `#rgb`/`#rrggbb` hex colours inside
//!   declaration blocks as numbers, numbers with units and `%` as numbers, and
//!   identifiers classified by context.
//! - At brace depth 0 (selector context) identifiers are `Tag` selectors,
//!   except after `.` (`Class`), after `#` (`Constant` id) and after `:`
//!   (pseudo-class/keyword); identifiers followed by `(` are functions.
//! - At brace depth > 0 (declaration context) identifiers followed by `:` are
//!   `Property` names, identifiers followed by `(` are `FunctionCall` names
//!   (`rgb`, `calc`, `var`), known CSS value keywords are `Keyword`s and
//!   everything else is a `Variable`.
//! - `MUST` advance by whole UTF-8 characters and never panic on incomplete or
//!   arbitrary Unicode input.

use super::{Scan, Sink::Sink, Theme::Scope};

/// Tokenizes `Source` as CSS (or SCSS/LESS with `LineComments`).
pub fn Fn(Source:&str, LineComments:bool, Sink:&mut Sink) {

	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = 0usize;

	let mut BraceDepth = 0u32;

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

		// Block comments.
		if Scan::StartsWith(Source, Pos, "/*") {
			let End = Scan::BlockCommentEnd(Source, Pos, "/*", "*/", false);

			Sink.PushScope(Scope::Comment, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Optional SCSS/LESS line comments.
		if LineComments && Scan::StartsWith(Source, Pos, "//") {
			let End = Scan::LineEnd(Source, Pos);

			Sink.PushScope(Scope::Comment, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Strings.
		if Byte == b'"' || Byte == b'\'' {
			Pos = Scan::DelimitedEnd(
				Source,

				Pos,

				1,

				if Byte == b'"' { "\"" } else { "'" },

				false,

				true,

				false,

				Scope::String,

				Sink,
			);

			continue;
		}

		// At-rules (`@media`, `@import`, `@keyframes`, ...).
		if Byte == b'@'
			&& Bytes
				.get(Pos + 1)
				.is_some_and(|Next| Next.is_ascii_alphabetic() || *Next == b'-')

		{
			let End = IdentEnd(Source, Pos + 1);

			Sink.PushScope(Scope::Keyword, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Custom properties / SCSS-style variables (`--name`).
		if Byte == b'-'
			&& Bytes.get(Pos + 1) == Some(&b'-')

			&& Bytes.get(Pos + 2).is_some_and(|Next| {
				Next.is_ascii_alphabetic() || *Next == b'_' || *Next == b'-'
			}) {
			let End = IdentEnd(Source, Pos + 2);

			Sink.PushScope(Scope::Variable, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Hex colours inside declaration blocks.
		if Byte == b'#' && BraceDepth > 0 {
			let mut End = Pos + 1;

			while End < Length && Bytes[End].is_ascii_hexdigit() {
				End += 1;
			}

			let ValidLength = matches!((End - (Pos + 1)), 3 | 4 | 6 | 8);

			let Boundary = Bytes.get(End).is_none_or(|Next| {
				!Next.is_ascii_alphanumeric() && *Next != b'_' && *Next != b'-'
			});

			if ValidLength && Boundary {
				Sink.PushScope(Scope::Number, &Source[Start..End]);

				Pos = End;

				continue;
			}
		}

		// Numbers with optional sign, fraction and unit/percent suffix.
		if Byte.is_ascii_digit()

			|| ((Byte == b'-' || Byte == b'+')
				&& Bytes.get(Pos + 1).is_some_and(|Next| Next.is_ascii_digit()))

			|| (Byte == b'.'
				&& Bytes.get(Pos + 1).is_some_and(|Next| Next.is_ascii_digit()))

		{
			let End = NumberEnd(Source, Pos);

			Sink.PushScope(Scope::Number, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Identifiers: selectors, properties, values and functions.
		if Byte.is_ascii_alphabetic()

			|| Byte == b'_'
			|| (Byte == b'-'
				&& Bytes.get(Pos + 1).is_some_and(|Next| {
					Next.is_ascii_alphabetic() || *Next == b'_'
				}))

			|| Byte >= 0x80
		{
			let End = IdentEnd(Source, Pos);

			let Word = &Source[Start..End];

			let Next = Scan::NextNonWhitespace(Source, End);

			let Scope_ = if BraceDepth > 0 {
				if Next == Some(b'(') {
					Scope::FunctionCall
				} else if Next == Some(b':')

					&& Bytes.get(
						Scan::NextNonWhitespaceIndex(Source, End)
							.unwrap_or(End)
							+ 1,
					) != Some(&b':')

				{
					Scope::Property
				} else if Scan::ContainsWord(
					{
						let Eliminated:&[&str] = &[
							"absolute",

							"alternate",

							"auto",

							"block",

							"bold",

							"border-box",

							"both",

							"bottom",

							"capitalize",

							"center",

							"column",

							"contain",

							"content-box",

							"cover",

							"currentColor",

							"dashed",

							"dotted",

							"ease",

							"fixed",

							"flex",

							"forwards",

							"grid",

							"hidden",

							"inherit",

							"initial",

							"inline",

							"inline-block",

							"italic",

							"left",

							"linear",

							"line-through",

							"local",

							"lowercase",

							"monospace",

							"none",

							"normal",

							"no-repeat",

							"nowrap",

							"pointer",

							"relative",

							"repeat",

							"revert",

							"right",

							"row",

							"scroll",

							"sans-serif",

							"serif",

							"solid",

							"space-around",

							"space-between",

							"sticky",

							"top",

							"transparent",

							"underline",

							"unset",

							"uppercase",

							"visible",

							"wrap",
						];
						Eliminated
					},
					Word,
					true,
				) {
					Scope::Keyword
				} else {
					Scope::Variable
				}
			} else if Next == Some(b'(') {
				Scope::FunctionCall
			} else {
				match PrevNonWhitespaceByte(Source, Start) {
					Some(b'.') => Scope::Class,

					Some(b'#') => Scope::Constant,

					Some(b':') => Scope::Keyword,

					_ => Scope::Tag,
				}
			};

			Sink.PushScope(Scope_, Word);

			Pos = End;

			continue;
		}

		// Braces drive the selector/declaration context.
		if Byte == b'{' {
			BraceDepth = BraceDepth.saturating_add(1);

			Sink.PushScope(Scope::Punctuation, &Source[Start..Start + 1]);

			Pos = Start + 1;

			continue;
		}

		if Byte == b'}' {
			BraceDepth = BraceDepth.saturating_sub(1);

			Sink.PushScope(Scope::Punctuation, &Source[Start..Start + 1]);

			Pos = Start + 1;

			continue;
		}

		// Punctuation and operators.
		if matches!(
			Byte,

			b'(' | b')'
				| b'['
				| b']'
				| b','
				| b';'
				| b':'
				| b'.'
				| b'!'
				| b'>'
				| b'+'
				| b'~'
				| b'*'
				| b'/'
				| b'='
				| b'&'
				| b'|'
				| b'^'
				| b'%'
				| b'#'
		) {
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

/// End index of a CSS identifier starting at `Start`.
fn IdentEnd(Source:&str, Start:usize) -> usize {

	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = Start;

	while Pos < Length {
		let Byte = Bytes[Pos];

		if Byte.is_ascii_alphanumeric() || matches!(Byte, b'_' | b'-') {
			Pos += 1;
		} else if Byte >= 0x80 {
			Pos = Scan::NextBoundary(Source, Pos);
		} else {
			break;
		}
	}

	Pos
}

/// End index of a CSS number (sign, digits, fraction, unit or `%`) starting at
/// `Start`.
fn NumberEnd(Source:&str, Start:usize) -> usize {

	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = Start;

	if Pos < Length && (Bytes[Pos] == b'-' || Bytes[Pos] == b'+') {
		Pos += 1;
	}

	while Pos < Length && (Bytes[Pos].is_ascii_digit() || Bytes[Pos] == b'_') {
		Pos += 1;
	}

	if Pos + 1 < Length && Bytes[Pos] == b'.' && Bytes[Pos + 1].is_ascii_digit()

	{
		Pos += 1;

		while Pos < Length
			&& (Bytes[Pos].is_ascii_digit() || Bytes[Pos] == b'_')

		{
			Pos += 1;
		}
	}

	while Pos < Length
		&& (Bytes[Pos].is_ascii_alphabetic() || Bytes[Pos] == b'%')

	{
		Pos += 1;
	}

	Pos
}

/// Last non-whitespace byte before `Index`, if any.
fn PrevNonWhitespaceByte(Source:&str, Index:usize) -> Option<u8> {

	let Bytes = Source.as_bytes();

	let mut Cursor = Index.min(Bytes.len());

	while Cursor > 0 {
		let Byte = Bytes[Cursor - 1];

		if Scan::IsWhitespaceByte(Byte) {
			Cursor -= 1;

			continue;
		}

		return Some(Byte);
	}

	None
}

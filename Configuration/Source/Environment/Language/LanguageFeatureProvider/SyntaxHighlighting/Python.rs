//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Python: Python lexer
//!
//! ## Contract
//!
//! - `Fn(Source, Sink)` tokenizes Python: `#` line comments, string literals
//!   with optional `r`/`b`/`f`/`u` prefixes and `'''`/`\"\"\"` triple quotes,
//!   escapes (not in raw strings), numbers (including `0x`/`0b`/`0o`, `_`
//!   separators and `j` suffixes), keywords, built-in types/constants,
//!   decorators, `def`/`class` declaration names, calls and properties.
//! - f-string `{...}` fields emit `Operator` braces and keep the field text as
//!   one string token (fields are not recursively lexed); `{{`/`}}` remain
//!   string content.
//! - An unterminated single-line string stops before the newline; an
//!   unterminated triple-quoted string runs to the end of the source.
//! - `MUST` advance by whole UTF-8 characters and never panic on incomplete or
//!   arbitrary Unicode input.

use super::{Scan, Sink::Sink, Theme::Scope};

/// Pending declaration context for the next identifier.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Declaration {
	/// No pending declaration.
	None,

	/// The next identifier is a function name after `def`.
	Function,

	/// The next identifier is a class name after `class`.
	Type,
}

/// Mutable lexer state.
struct State {
	/// Pending `def`/`class` declaration.
	Declaration: Declaration,

	/// Inside a decorator name chain after `@`.
	Decorator: bool,
}

/// Tokenizes `Source` as Python.
pub fn Fn(Source: &str, Sink: &mut Sink) {
	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = 0usize;

	let mut State = State { Declaration: Declaration::None, Decorator: false };

	while Pos < Length {
		let Start = Pos;

		let Byte = Bytes[Pos];

		// Whitespace (a newline ends a decorator line).
		if Scan::IsWhitespaceByte(Byte) {
			let mut End = Pos + 1;

			while End < Length && Scan::IsWhitespaceByte(Bytes[End]) {
				End += 1;
			}

			if Source[Start..End].contains('\n') {
				State.Decorator = false;

				State.Declaration = Declaration::None;
			}

			Sink.PushScope(Scope::Default, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Comments.
		if Byte == b'#' {
			let End = Scan::LineEnd(Source, Pos);

			Sink.PushScope(Scope::Comment, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// String literals with optional prefixes.
		if let Some((PrefixLen, Quote, Triple, Raw, Formatted)) =
			StringPrefix(Source, Pos)
		{
			let End = LexString(
				Source, Pos, PrefixLen, Quote, Triple, Raw, Formatted, Sink,
			);

			Pos = End;

			State.Declaration = Declaration::None;

			continue;
		}

		// Numbers.
		if Byte.is_ascii_digit()
			|| (Byte == b'.'
				&& Bytes.get(Pos + 1).is_some_and(|Next| Next.is_ascii_digit()))
		{
			let End = Scan::NumberEnd(Source, Pos, false);

			Sink.PushScope(Scope::Number, &Source[Start..End]);

			Pos = End;

			State.Declaration = Declaration::None;

			continue;
		}

		// Identifiers.
		if let Some(Char) = Source[Pos..].chars().next() {
			if Scan::IsIdentifierStart(Char) {
				let WordEnd = Scan::IdentifierEnd(Source, Pos);

				let Word = &Source[Pos..WordEnd];

				Pos = WordEnd;

				LexWord(Source, Word, WordEnd, Sink, &mut State);

				continue;
			}
		}

		// Decorator prefix.
		if Byte == b'@' {
			Sink.PushScope(Scope::Operator, &Source[Start..Start + 1]);

			Pos = Start + 1;

			State.Decorator = true;

			State.Declaration = Declaration::None;

			continue;
		}

		// Operators.
		if Scan::IsOperatorByte(Byte) {
			let mut End = Pos + 1;

			while End < Length && Scan::IsOperatorByte(Bytes[End]) {
				End += 1;
			}

			Sink.PushScope(Scope::Operator, &Source[Start..End]);

			Pos = End;

			State.Declaration = Declaration::None;

			State.Decorator = false;

			continue;
		}

		// Punctuation (`.` keeps a decorator name chain open).
		if Scan::IsPunctuationByte(Byte) {
			Sink.PushScope(Scope::Punctuation, &Source[Start..Start + 1]);

			Pos = Start + 1;

			State.Declaration = Declaration::None;

			if Byte != b'.' {
				State.Decorator = false;
			}

			continue;
		}

		// Any other character: default.
		let End = Scan::NextBoundary(Source, Pos);

		Sink.PushScope(Scope::Default, &Source[Start..End]);

		Pos = End;

		State.Declaration = Declaration::None;
	}
}

/// Classifies one Python identifier word.
fn LexWord(
	Source: &str,

	Word: &str,

	WordEnd: usize,

	Sink: &mut Sink,

	State: &mut State,
) {
	if State.Declaration == Declaration::Function {
		State.Declaration = Declaration::None;

		Sink.PushScope(Scope::Function, Word);

		return;
	}

	if State.Declaration == Declaration::Type {
		State.Declaration = Declaration::None;

		Sink.PushScope(Scope::Type, Word);

		return;
	}

	if State.Decorator {
		Sink.PushScope(Scope::Function, Word);

		return;
	}

	if Word == "def" {
		State.Declaration = Declaration::Function;

		Sink.PushScope(Scope::Keyword, Word);

		return;
	}

	if Word == "class" {
		State.Declaration = Declaration::Type;

		Sink.PushScope(Scope::Keyword, Word);

		return;
	}

	if Scan::ContainsWord(
		{
			let Eliminated: &[&str] = &[
				"True",
				"False",
				"None",
				"self",
				"cls",
				"NotImplemented",
				"Ellipsis",
			];

			Eliminated
		},
		Word,
		false,
	) {
		Sink.PushScope(Scope::Constant, Word);

		return;
	}

	if Scan::ContainsWord(
		{
			let Eliminated: &[&str] = &[
				"and", "as", "assert", "async", "await", "break", "class",
				"continue", "def", "del", "elif", "else", "except", "finally",
				"for", "from", "global", "if", "import", "in", "is", "lambda",
				"nonlocal", "not", "or", "pass", "raise", "return", "try",
				"while", "with", "yield",
			];

			Eliminated
		},
		Word,
		false,
	) {
		Sink.PushScope(Scope::Keyword, Word);

		return;
	}

	if Scan::ContainsWord(
		{
			let Eliminated: &[&str] = &[
				"Any",
				"ArithmeticError",
				"AssertionError",
				"AttributeError",
				"BaseException",
				"Callable",
				"ConnectionError",
				"Dict",
				"Exception",
				"FileNotFoundError",
				"Final",
				"Generator",
				"IOError",
				"ImportError",
				"IndexError",
				"Iterable",
				"Iterator",
				"KeyError",
				"List",
				"LookupError",
				"Mapping",
				"ModuleNotFoundError",
				"NameError",
				"NotImplementedError",
				"Optional",
				"OSError",
				"OverflowError",
				"PermissionError",
				"RecursionError",
				"RuntimeError",
				"Sequence",
				"Set",
				"StopIteration",
				"TimeoutError",
				"Tuple",
				"TypeError",
				"UnicodeDecodeError",
				"UnicodeEncodeError",
				"Union",
				"ValueError",
				"ZeroDivisionError",
				"bool",
				"bytearray",
				"bytes",
				"complex",
				"dict",
				"float",
				"frozenset",
				"int",
				"list",
				"memoryview",
				"object",
				"range",
				"set",
				"str",
				"tuple",
				"type",
			];

			Eliminated
		},
		Word,
		false,
	) {
		Sink.PushScope(Scope::Type, Word);

		return;
	}

	if Scan::IsConstantName(Word) {
		Sink.PushScope(Scope::Constant, Word);

		return;
	}

	if Scan::IsTypeName(Word) {
		Sink.PushScope(Scope::Type, Word);

		return;
	}

	let Next = Scan::NextNonWhitespace(Source, WordEnd);

	if Next == Some(b'(') {
		Sink.PushScope(Scope::FunctionCall, Word);

		return;
	}

	if Next == Some(b':') {
		if let Some(Index) = Scan::NextNonWhitespaceIndex(Source, WordEnd) {
			let After = Source.as_bytes().get(Index + 1).copied();

			if After != Some(b':') && After != Some(b'=') {
				Sink.PushScope(Scope::Property, Word);

				return;
			}
		}
	}

	Sink.PushScope(Scope::Variable, Word);
}

/// Detects a Python string literal start at `Pos`.
///
/// Returns `(prefix length, quote byte, triple quoted, raw, formatted)` when
/// `Pos` begins an optional 1-2 letter prefix from `r`/`b`/`f`/`u` followed
/// by a single or triple quote.
fn StringPrefix(
	Source: &str,

	Pos: usize,
) -> Option<(usize, u8, bool, bool, bool)> {
	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Cursor = Pos;

	let mut PrefixLen = 0usize;

	let mut Raw = false;

	let mut Formatted = false;

	while Cursor < Length && PrefixLen < 2 {
		let Byte = Bytes[Cursor];

		let Lower = Byte.to_ascii_lowercase();

		if Lower == b'r' || Lower == b'b' || Lower == b'f' || Lower == b'u' {
			if Lower == b'r' {
				Raw = true;
			}

			if Lower == b'f' {
				Formatted = true;
			}

			PrefixLen += 1;

			Cursor += 1;
		} else {
			break;
		}
	}

	if Cursor >= Length {
		return None;
	}

	let Quote = Bytes[Cursor];

	if Quote != b'"' && Quote != b'\'' {
		return None;
	}

	let Triple = Scan::StartsWith(
		Source,
		Cursor,
		if Quote == b'"' { "\"\"\"" } else { "'''" },
	);

	Some((PrefixLen, Quote, Triple, Raw, Formatted))
}

/// Lexes one Python string literal starting at `Start`.
#[allow(clippy::too_many_arguments)]
fn LexString(
	Source: &str,

	Start: usize,

	PrefixLen: usize,

	Quote: u8,

	Triple: bool,

	Raw: bool,

	Formatted: bool,

	Sink: &mut Sink,
) -> usize {
	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = Start + PrefixLen + (if Triple { 3usize } else { 1usize });

	let mut Segment = Start;

	while Pos < Length {
		let Byte = Bytes[Pos];

		if Byte == b'\\' {
			if Raw {
				// Raw strings keep the backslash as content, but it still
				// prevents the following quote from terminating the string.
				Pos += 1;

				if Pos < Length {
					Pos = Scan::NextBoundary(Source, Pos);
				}

				continue;
			}

			if Pos > Segment {
				Sink.PushScope(Scope::String, &Source[Segment..Pos]);
			}

			let EscapeStart = Pos;

			Pos += 1;

			if Pos < Length {
				if Bytes[Pos] == b'\r'
					&& Pos + 1 < Length
					&& Bytes[Pos + 1] == b'\n'
				{
					Pos += 2;
				} else {
					Pos = Scan::NextBoundary(Source, Pos);
				}
			}

			Sink.PushScope(Scope::Escape, &Source[EscapeStart..Pos]);

			Segment = Pos;

			continue;
		}

		if Formatted && Byte == b'{' {
			if Bytes.get(Pos + 1) == Some(&b'{') {
				Pos += 2;

				continue;
			}

			if Pos > Segment {
				Sink.PushScope(Scope::String, &Source[Segment..Pos]);
			}

			Sink.PushScope(Scope::Operator, &Source[Pos..Pos + 1]);

			Pos += 1;

			let End = FieldEnd(Source, Pos);

			if End > Pos && Bytes[End - 1] == b'}' {
				if End - 1 > Pos {
					Sink.PushScope(Scope::String, &Source[Pos..End - 1]);
				}

				Sink.PushScope(Scope::Operator, &Source[End - 1..End]);
			} else if End > Pos {
				Sink.PushScope(Scope::String, &Source[Pos..End]);
			}

			Pos = End;

			Segment = Pos;

			continue;
		}

		if Formatted && Byte == b'}' && Bytes.get(Pos + 1) == Some(&b'}') {
			Pos += 2;

			continue;
		}

		// Closing delimiter.
		if Triple {
			if Scan::StartsWith(
				Source,
				Pos,
				if Quote == b'"' { "\"\"\"" } else { "'''" },
			) {
				Pos += 3;

				Sink.PushScope(Scope::String, &Source[Segment..Pos]);

				return Pos;
			}
		} else if Byte == Quote {
			Pos += 1;

			Sink.PushScope(Scope::String, &Source[Segment..Pos]);

			return Pos;
		}

		// An unterminated single-line string stops before the newline.
		if !Triple && Byte == b'\n' {
			if Pos > Segment {
				Sink.PushScope(Scope::String, &Source[Segment..Pos]);
			}

			return Pos;
		}

		Pos = Scan::NextBoundary(Source, Pos);
	}

	if Pos > Segment {
		Sink.PushScope(Scope::String, &Source[Segment..Pos]);
	}

	Pos
}

/// Finds the end of an f-string replacement field starting just after `{`;
/// returns the index just past the matching `}` or the source length.
fn FieldEnd(Source: &str, Start: usize) -> usize {
	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = Start;

	let mut Depth = 1usize;

	while Pos < Length {
		let Byte = Bytes[Pos];

		if Byte == b'{' {
			Depth += 1;

			Pos += 1;

			continue;
		}

		if Byte == b'}' {
			Depth -= 1;

			Pos += 1;

			if Depth == 0 {
				return Pos;
			}

			continue;
		}

		if Byte == b'\'' || Byte == b'"' {
			Pos += 1;

			while Pos < Length {
				let Inner = Bytes[Pos];

				if Inner == b'\\' {
					Pos += 1;

					if Pos < Length {
						Pos = Scan::NextBoundary(Source, Pos);
					}

					continue;
				}

				if Inner == Byte {
					Pos += 1;

					break;
				}

				Pos = Scan::NextBoundary(Source, Pos);
			}

			continue;
		}

		Pos = Scan::NextBoundary(Source, Pos);
	}

	Length
}

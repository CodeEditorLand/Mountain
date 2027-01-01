//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Scan: shared lexer helpers
//!
//! ## Contract
//!
//! - Byte-level predicates (`IsWhitespaceByte`, `IsOperatorByte`,
//!   `IsPunctuationByte`) only classify ASCII bytes.
//! - Character-level predicates (`IsIdentifierStart`, `IsIdentifierContinue`)
//!   treat every non-ASCII character as an identifier character, so arbitrary
//!   Unicode stays attached to its word and is never split mid-character.
//! - `NextBoundary` advances by one whole UTF-8 character; every helper that
//!   takes or returns a byte index expects a char boundary (or returns one),
//!   and no helper slices a `&str` at a non-boundary index.
//! - `BlockCommentEnd` handles nested and unterminated block comments;
//!   `LineEnd` returns the index of `\n` or the source length.
//! - `IsConstantName` matches `UPPER_CASE` names of length >= 2; `IsTypeName`
//!   matches PascalCase names with at least one lowercase ASCII letter.

/// ASCII whitespace: space, tab, newline, carriage return, vertical tab and
/// form feed.
pub fn IsWhitespaceByte(Byte: u8) -> bool {
	matches!(Byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C)
}

/// ASCII operator characters grouped into one operator token when adjacent.
pub fn IsOperatorByte(Byte: u8) -> bool {
	matches!(
		Byte,
		b'+' | b'-'
			| b'*'
			| b'/'
			| b'%'
			| b'='
			| b'!'
			| b'<'
			| b'>'
			| b'&'
			| b'|'
			| b'^'
			| b'~'
			| b'?'
			| b'@'
			| b'#'
	)
}

/// ASCII punctuation characters emitted one at a time.
pub fn IsPunctuationByte(Byte: u8) -> bool {
	matches!(
		Byte,
		b'(' | b')' | b'[' | b']' | b'{' | b'}' | b',' | b';' | b':' | b'.'
	)
}

/// Whether `Char` can start an identifier.
pub fn IsIdentifierStart(Char: char) -> bool {
	Char == '_' || Char == '$' || Char.is_alphabetic() || !Char.is_ascii()
}

/// Whether `Char` can continue an identifier.
pub fn IsIdentifierContinue(Char: char) -> bool {
	Char == '_' || Char == '$' || Char.is_alphanumeric() || !Char.is_ascii()
}

/// Whether `Byte` is an ASCII decimal digit.
pub fn IsDigit(Byte: u8) -> bool { Byte.is_ascii_digit() }

/// Whether `Word` is a conventional `UPPER_CASE` constant name: at least two
/// characters, only ASCII uppercase letters, digits and underscores, with at
/// least one uppercase letter.
pub fn IsConstantName(Word: &str) -> bool {
	let mut Count = 0usize;

	let mut HasUpper = false;

	for Char in Word.chars() {
		Count += 1;

		if Char.is_ascii_uppercase() {
			HasUpper = true;
		} else if Char.is_ascii_digit() || Char == '_' {
			// allowed
		} else {
			return false;
		}
	}

	HasUpper && Count >= 2
}

/// Whether `Word` is a conventional PascalCase type name: starts with an
/// ASCII uppercase letter, contains at least one ASCII lowercase letter, and
/// otherwise only ASCII uppercase letters, digits or underscores.
pub fn IsTypeName(Word: &str) -> bool {
	let mut Chars = Word.chars();

	let Some(First) = Chars.next() else {
		return false;
	};

	if !First.is_ascii_uppercase() {
		return false;
	}

	let mut HasLower = false;

	for Char in Chars {
		if Char.is_ascii_lowercase() {
			HasLower = true;
		} else if Char.is_ascii_uppercase()
			|| Char.is_ascii_digit()
			|| Char == '_'
		{
			// allowed
		} else {
			return false;
		}
	}

	HasLower
}

/// Whether `List` contains `Word`, optionally ignoring ASCII case.
pub fn ContainsWord(List: &[&str], Word: &str, CaseInsensitive: bool) -> bool {
	List.iter().any(|Entry| {
		if CaseInsensitive {
			Word.eq_ignore_ascii_case(Entry)
		} else {
			*Entry == Word
		}
	})
}

/// Whether `Source` at `Index` starts with the ASCII `Prefix`.
pub fn StartsWith(Source: &str, Index: usize, Prefix: &str) -> bool {
	Source
		.as_bytes()
		.get(Index..)
		.is_some_and(|Rest| Rest.starts_with(Prefix.as_bytes()))
}

/// Advances `Index` by one whole UTF-8 character, clamped to the source length.
pub fn NextBoundary(Source: &str, Index: usize) -> usize {
	if Index >= Source.len() {
		return Source.len();
	}

	Index
		+ Source[Index..]
			.chars()
			.next()
			.map(|Char| Char.len_utf8())
			.unwrap_or(1)
}

/// Index of the next `\n` at or after `From`, or the source length.
pub fn LineEnd(Source: &str, From: usize) -> usize {
	Source
		.as_bytes()
		.get(From..)
		.and_then(|Rest| Rest.iter().position(|Byte| *Byte == b'\n'))
		.map(|Offset| From + Offset)
		.unwrap_or(Source.len())
}

/// Index of the first byte of the line containing `Index`.
pub fn LineStartOf(Source: &str, Index: usize) -> usize {
	let Clamped = Index.min(Source.len());

	Source.as_bytes()[..Clamped]
		.iter()
		.rposition(|Byte| *Byte == b'\n')
		.map(|Position| Position + 1)
		.unwrap_or(0)
}

/// Number of leading space/tab bytes on the line starting at `LineStart`.
pub fn IndentOf(Source: &str, LineStart: usize) -> usize {
	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Count = 0usize;

	while LineStart + Count < Length
		&& matches!(Bytes[LineStart + Count], b' ' | b'\t')
	{
		Count += 1;
	}

	Count
}

/// Whether the bytes `Start..End` contain only ASCII whitespace.
pub fn IsBlankRange(Source: &str, Start: usize, End: usize) -> bool {
	Source
		.as_bytes()
		.get(Start..End)
		.is_some_and(|Slice| Slice.iter().all(|Byte| IsWhitespaceByte(*Byte)))
}

/// Index of the first non-whitespace byte at or after `From`.
pub fn NextNonWhitespaceIndex(Source: &str, From: usize) -> Option<usize> {
	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = From;

	while Pos < Length && IsWhitespaceByte(Bytes[Pos]) {
		Pos += 1;
	}

	if Pos < Length { Some(Pos) } else { None }
}

/// First non-whitespace byte at or after `From`.
pub fn NextNonWhitespace(Source: &str, From: usize) -> Option<u8> {
	NextNonWhitespaceIndex(Source, From).map(|Index| Source.as_bytes()[Index])
}

/// Whether every byte from the start of the current line to `Index` is a
/// space or tab (i.e. only indentation precedes `Index` on its line).
pub fn AtLineStart(Source: &str, Index: usize) -> bool {
	let Bytes = Source.as_bytes();

	let mut Cursor = Index.min(Bytes.len());

	while Cursor > 0 {
		let Byte = Bytes[Cursor - 1];

		if Byte == b'\n' {
			return true;
		}

		if Byte == b' ' || Byte == b'\t' || Byte == b'\r' {
			Cursor -= 1;

			continue;
		}

		return false;
	}

	true
}

/// Advances over the whole identifier starting at `Start`.
pub fn IdentifierEnd(Source: &str, Start: usize) -> usize {
	let Length = Source.len();

	let mut Pos = Start;

	while Pos < Length {
		let Some(Char) = Source[Pos..].chars().next() else {
			break;
		};

		if IsIdentifierContinue(Char) {
			Pos += Char.len_utf8();
		} else {
			break;
		}
	}

	Pos
}

/// End index of a (possibly nested) block comment starting at `Start` with
/// the ASCII delimiters `Open`/`Close`. An unterminated comment runs to the
/// end of the source.
pub fn BlockCommentEnd(
	Source: &str,

	Start: usize,

	Open: &str,

	Close: &str,

	Nested: bool,
) -> usize {
	let Length = Source.len();

	let mut Pos = Start.saturating_add(Open.len());

	if Pos > Length {
		return Length;
	}

	let mut Depth = 1usize;

	while Pos < Length {
		if Nested && StartsWith(Source, Pos, Open) {
			Depth += 1;

			Pos += Open.len();

			continue;
		}

		if StartsWith(Source, Pos, Close) {
			Depth -= 1;

			Pos += Close.len();

			if Depth == 0 {
				return Pos;
			}

			continue;
		}

		Pos = NextBoundary(Source, Pos);
	}

	Length
}

/// Scans a quoted string or quoted identifier starting at `Start`.
///
/// `OpenLen` is the length of the opening delimiter, `Close` the ASCII closing
/// delimiter, `Multiline` whether raw newlines stay inside the token,
/// `BackslashEscapes` whether `\` escapes the next character (emitted as an
/// `Escape` token), and `DoubledClose` whether a doubled closing delimiter
/// (`''`, `""`) is an escaped delimiter. Content is emitted with
/// `ContentScope`. Returns the index just past the token (or the line/input
/// end when unterminated).
pub fn DelimitedEnd(
	Source: &str,

	Start: usize,

	OpenLen: usize,

	Close: &str,

	Multiline: bool,

	BackslashEscapes: bool,

	DoubledClose: bool,

	ContentScope: super::Theme::Scope,

	Sink: &mut super::Sink::Sink,
) -> usize {
	use super::Theme::Scope;

	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let CloseBytes = Close.as_bytes();

	let CloseLen = CloseBytes.len();

	let mut Pos = Start.saturating_add(OpenLen);

	if Pos > Length {
		Pos = Length;
	}

	let mut Segment = Start;

	while Pos < Length {
		let Byte = Bytes[Pos];

		if BackslashEscapes && Byte == b'\\' {
			if Pos > Segment {
				Sink.PushScope(ContentScope, &Source[Segment..Pos]);
			}

			let EscapeStart = Pos;

			Pos += 1;

			if Pos < Length {
				if Bytes[Pos] == b'\r'
					&& Pos + 1 < Length
					&& Bytes[Pos + 1] == b'\n'
				{
					Pos += 2;
				} else if Bytes[Pos] == b'\n' {
					Pos += 1;
				} else {
					Pos = NextBoundary(Source, Pos);
				}
			}

			Sink.PushScope(Scope::Escape, &Source[EscapeStart..Pos]);

			Segment = Pos;

			continue;
		}

		if StartsWith(Source, Pos, Close) {
			if DoubledClose && Bytes.get(Pos + CloseLen) == Some(&CloseBytes[0])
			{
				Pos += CloseLen + 1;

				continue;
			}

			Pos += CloseLen;

			Sink.PushScope(ContentScope, &Source[Segment..Pos]);

			return Pos;
		}

		if !Multiline && Byte == b'\n' {
			if Pos > Segment {
				Sink.PushScope(ContentScope, &Source[Segment..Pos]);
			}

			return Pos;
		}

		Pos = NextBoundary(Source, Pos);
	}

	if Pos > Segment {
		Sink.PushScope(ContentScope, &Source[Segment..Pos]);
	}

	Pos
}

/// End index of a numeric literal starting at `Start`.
///
/// Handles decimal digits with `_` separators, a fraction only when `.` is
/// followed by a digit (so `1..10` keeps `..` as an operator), an exponent
/// with optional sign, `0x`/`0b`/`0o` prefixes, and identifier-like suffixes
/// (`u32`, `f64`, `n`, `px`, `j`, ...). With `SQLLike`, date/time pieces
/// (letters, `_` and `.`) continue the number token.
pub fn NumberEnd(Source: &str, Start: usize, SQLLike: bool) -> usize {
	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = Start;

	let mut Prefixed = false;

	if Pos < Length && Bytes[Pos] == b'.' {
		Pos += 1;
	}

	if Pos < Length && Bytes[Pos] == b'0' && Pos + 1 < Length {
		let Next = Bytes[Pos + 1];

		if Next == b'x' || Next == b'X' {
			Pos += 2;

			Prefixed = true;

			while Pos < Length
				&& (Bytes[Pos].is_ascii_hexdigit() || Bytes[Pos] == b'_')
			{
				Pos += 1;
			}
		} else if Next == b'b' || Next == b'B' {
			Pos += 2;

			Prefixed = true;

			while Pos < Length && matches!(Bytes[Pos], b'0' | b'1' | b'_') {
				Pos += 1;
			}
		} else if Next == b'o' || Next == b'O' {
			Pos += 2;

			Prefixed = true;

			while Pos < Length
				&& ((b'0'..=b'7').contains(&Bytes[Pos]) || Bytes[Pos] == b'_')
			{
				Pos += 1;
			}
		}
	}

	if !Prefixed {
		while Pos < Length
			&& (Bytes[Pos].is_ascii_digit() || Bytes[Pos] == b'_')
		{
			Pos += 1;
		}

		if Pos + 1 < Length
			&& Bytes[Pos] == b'.'
			&& Bytes[Pos + 1].is_ascii_digit()
		{
			Pos += 1;

			while Pos < Length
				&& (Bytes[Pos].is_ascii_digit() || Bytes[Pos] == b'_')
			{
				Pos += 1;
			}
		}

		if Pos < Length && (Bytes[Pos] == b'e' || Bytes[Pos] == b'E') {
			let mut Cursor = Pos + 1;

			if Cursor < Length
				&& (Bytes[Cursor] == b'+' || Bytes[Cursor] == b'-')
			{
				Cursor += 1;
			}

			if Cursor < Length && Bytes[Cursor].is_ascii_digit() {
				Pos = Cursor + 1;

				while Pos < Length
					&& (Bytes[Pos].is_ascii_digit() || Bytes[Pos] == b'_')
				{
					Pos += 1;
				}
			}
		}
	}

	if SQLLike {
		while Pos < Length
			&& (Bytes[Pos].is_ascii_alphanumeric()
				|| Bytes[Pos] == b'_'
				|| Bytes[Pos] == b'.')
		{
			Pos += 1;
		}
	} else {
		while Pos < Length
			&& (Bytes[Pos].is_ascii_alphanumeric() || Bytes[Pos] == b'_')
		{
			Pos += 1;
		}
	}

	Pos
}

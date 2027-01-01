//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Code: C-like and SQL lexer
//!
//! ## Contract
//!
//! - `Fn(Source, Language, Sink)` tokenizes Rust, JavaScript, TypeScript, C,
//!   C++, C#, Java, Go and SQL using the `CodeSpec::Spec` tables.
//! - Comments: `LineComments` run to the end of the line; `BlockComments` use
//!   the spec's open/close pair and nest only when `NestedBlocks` is set
//!   (Rust); unterminated comments run to the end of the source.
//! - Strings: backslash escapes are emitted as `Escape` tokens and never
//!   terminate the string; SQL doubles `''` inside strings and treats `"..."`/
//!   `` `...` `` as quoted identifiers; Rust raw strings (`r#"..."#`,
//!   `br#"..."#`), byte/char literals and lifetimes are recognized; C# verbatim
//!   strings (`@"..."`, `$@"..."`, `@$"..."`) double `"` to escape; Java/C#
//!   triple-quoted strings span lines; Go backtick strings are raw.
//! - JavaScript/TypeScript: template literals emit string segments, `Escape`
//!   tokens and `Operator` `${`/`}` delimiters with the embedded expression
//!   lexed as code (up to `MAX_TEMPLATE_NESTING`, brace-balanced); `/.../flags`
//!   is a `Regex` token only when the previous significant token allows an
//!   expression to start and a closing `/` exists on the same line, otherwise
//!   `/` is an operator.
//! - Identifiers: keywords/types/constants come from the spec (case-insensitive
//!   for SQL); the identifier after a `FunctionKeywords`/`TypeKeywords` word is
//!   a function/type declaration; `UPPER_CASE` names are constants; PascalCase
//!   names are types; names followed by `(` are calls; names followed by `:`
//!   (not `::`/`:=`) are properties; everything else is a variable.
//! - Numbers: decimal, fraction, exponent, `0x`/`0b`/`0o` prefixes and
//!   identifier-like suffixes; `1..10` keeps `..` as an operator.
//! - `MUST` advance by whole UTF-8 characters and never slice inside one.

use super::{
	CodeSpec::{Spec, SpecOf},
	Languages::Language,
	Limits::MAX_TEMPLATE_NESTING,
	Scan,
	Sink::Sink,
	Theme::Scope,
};

/// What the next identifier should be coloured as because of a preceding
/// declaration keyword.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Declaration {

	/// No pending declaration.
	None,

	/// The next identifier is a function declaration name.
	Function,

	/// The next identifier is a type/class declaration name.
	Type,
}

/// Mutable per-range lexer state.
struct State {

	/// Whether `/` may start a regex literal (JavaScript/TypeScript).
	RegexAllowed:bool,

	/// Pending declaration context for the next identifier.
	Declaration:Declaration,

	/// Brace depth inside a template interpolation (`StopAtBrace` mode).
	BraceDepth:u32,
}

/// Tokenizes `Source` as `Language` (a code language with a `CodeSpec`).
pub fn Fn(Source:&str, Language:Language, Sink:&mut Sink) {

	let Some(Spec) = SpecOf(Language) else {
		return;
	};

	let mut State = State {
		RegexAllowed:true,

		Declaration:Declaration::None,

		BraceDepth:0,
	};

	let _ = LexLoop(Source, Language, Spec, Sink, 0, &mut State, 0, false);
}

/// Lexes from `Pos`. With `StopAtBrace`, returns just after the `}` that
/// closes the current template interpolation (tracking nested braces).
fn LexLoop(
	Source:&str,

	Language:Language,

	Spec:&'static Spec,

	Sink:&mut Sink,

	mut Pos:usize,

	State:&mut State,

	Nesting:u32,

	StopAtBrace:bool,
) -> usize {

	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	while Pos < Length {
		let Start = Pos;

		let Byte = Bytes[Pos];

		// Whitespace is emitted as default so tokens cover every byte.
		if Scan::IsWhitespaceByte(Byte) {
			let mut End = Pos + 1;

			while End < Length && Scan::IsWhitespaceByte(Bytes[End]) {
				End += 1;
			}

			Sink.PushScope(Scope::Default, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Line comments.
		let mut LineComment = false;

		for &Prefix in Spec.LineComments {
			if Scan::StartsWith(Source, Pos, Prefix) {
				let End = Scan::LineEnd(Source, Pos);

				Sink.PushScope(Scope::Comment, &Source[Start..End]);

				Pos = End;

				LineComment = true;

				break;
			}
		}

		if LineComment {
			continue;
		}

		// Block comments.
		let mut BlockComment = false;

		for &(Open, Close) in Spec.BlockComments {
			if Scan::StartsWith(Source, Pos, Open) {
				let End = Scan::BlockCommentEnd(
					Source,

					Pos,

					Open,

					Close,

					Spec.NestedBlocks,
				);

				Sink.PushScope(Scope::Comment, &Source[Start..End]);

				Pos = End;

				BlockComment = true;

				break;
			}
		}

		if BlockComment {
			continue;
		}

		// Rust raw strings, byte/C strings, byte chars and lifetimes/chars.
		if Language == Language::Rust {
			if let Some((PrefixLen, Hashes)) = RustRawPrefix(Source, Pos) {
				let End = RustRawEnd(Source, Pos + PrefixLen, Hashes);

				Sink.PushScope(Scope::String, &Source[Start..End]);

				Pos = End;

				State.RegexAllowed = false;

				State.Declaration = Declaration::None;

				continue;
			}

			if (Byte == b'b' || Byte == b'c')

				&& Bytes.get(Pos + 1) == Some(&b'"')

			{
				Sink.PushScope(Scope::String, &Source[Pos..Pos + 1]);

				let End =
					LexQuoted(Source, Pos + 1, b'"', false, true, false, Sink);

				Pos = End;

				State.RegexAllowed = false;

				State.Declaration = Declaration::None;

				continue;
			}

			if Byte == b'b' && Bytes.get(Pos + 1) == Some(&b'\'') {
				Sink.PushScope(Scope::String, &Source[Pos..Pos + 1]);

				let End =
					LexQuoted(Source, Pos + 1, b'\'', false, true, false, Sink);

				Pos = End;

				State.RegexAllowed = false;

				State.Declaration = Declaration::None;

				continue;
			}

			if Byte == b'\'' {
				let End = LexRustQuote(Source, Pos, Sink);

				Pos = End;

				State.RegexAllowed = false;

				State.Declaration = Declaration::None;

				continue;
			}
		}

		// C# verbatim strings: @"...", $@"...", @$"...".
		if Language == Language::CSharp {
			let Verbatim = if Byte == b'@' && Bytes.get(Pos + 1) == Some(&b'"')

			{
				Some(1usize)
			} else if Byte == b'$'
				&& Bytes.get(Pos + 1) == Some(&b'@')

				&& Bytes.get(Pos + 2) == Some(&b'"')

			{
				Some(2usize)
			} else if Byte == b'@'
				&& Bytes.get(Pos + 1) == Some(&b'$')

				&& Bytes.get(Pos + 2) == Some(&b'"')

			{
				Some(2usize)
			} else {
				None
			};

			if let Some(Prefix) = Verbatim {
				Sink.PushScope(Scope::String, &Source[Start..Pos + Prefix]);

				let End = LexVerbatim(Source, Pos + Prefix, Sink);

				Pos = End;

				State.RegexAllowed = false;

				State.Declaration = Declaration::None;

				continue;
			}
		}

		// Java text blocks and C# raw strings.
		if Spec.TripleDoubleQuotes && Scan::StartsWith(Source, Pos, "\"\"\"") {
			let End = Scan::DelimitedEnd(
				Source,

				Pos,

				3,

				"\"\"\"",

				true,

				Language == Language::Java,

				false,

				Scope::String,

				Sink,
			);

			Pos = End;

			State.RegexAllowed = false;

			State.Declaration = Declaration::None;

			continue;
		}

		// JavaScript/TypeScript template literals.
		if Spec.TemplateLiterals && Byte == b'`' {
			let End = LexTemplate(Source, Pos, Language, Spec, Sink, Nesting);

			Pos = End;

			State.RegexAllowed = false;

			State.Declaration = Declaration::None;

			continue;
		}

		// Go raw backtick strings.
		if Spec.BacktickRaw && Byte == b'`' {
			let End = Scan::DelimitedEnd(
				Source,

				Pos,

				1,

				"`",

				true,

				false,

				false,

				Scope::String,

				Sink,
			);

			Pos = End;

			State.RegexAllowed = false;

			State.Declaration = Declaration::None;

			continue;
		}

		// SQL double-quoted identifiers.
		if Spec.DoubleQuoteIdentifier && Byte == b'"' {
			let End = Scan::DelimitedEnd(
				Source,

				Pos,

				1,

				"\"",

				false,

				false,

				true,

				Scope::Variable,

				Sink,
			);

			Pos = End;

			State.RegexAllowed = false;

			State.Declaration = Declaration::None;

			continue;
		}

		// SQL backtick-quoted identifiers.
		if Spec.BacktickIdentifier && Byte == b'`' {
			let End = Scan::DelimitedEnd(
				Source,

				Pos,

				1,

				"`",

				false,

				false,

				true,

				Scope::Variable,

				Sink,
			);

			Pos = End;

			State.RegexAllowed = false;

			State.Declaration = Declaration::None;

			continue;
		}

		// JavaScript/TypeScript regex literals where safe.
		if Spec.RegexLiterals && Byte == b'/' && State.RegexAllowed {
			if let Some(End) = RegexLiteralEnd(Source, Pos) {
				Sink.PushScope(Scope::Regex, &Source[Start..End]);

				Pos = End;

				State.RegexAllowed = false;

				State.Declaration = Declaration::None;

				continue;
			}
		}

		// Double-quoted strings.
		if Byte == b'"' {
			let End = LexQuoted(Source, Pos, b'"', false, true, false, Sink);

			Pos = End;

			State.RegexAllowed = false;

			State.Declaration = Declaration::None;

			continue;
		}

		// Single-quoted strings, char literals and SQL strings.
		if Byte == b'\'' {
			let End = LexQuoted(
				Source,

				Pos,

				b'\'',

				Spec.SingleQuoteMultiline,

				!Spec.DoubledQuoteEscape,

				Spec.DoubledQuoteEscape,

				Sink,
			);

			Pos = End;

			State.RegexAllowed = false;

			State.Declaration = Declaration::None;

			continue;
		}

		// Numbers (including leading-dot fractions).
		if Byte.is_ascii_digit()

			|| (Byte == b'.'
				&& Bytes.get(Pos + 1).is_some_and(|Next| Next.is_ascii_digit()))

		{
			let End = Scan::NumberEnd(Source, Pos, Spec.DoubledQuoteEscape);

			Sink.PushScope(Scope::Number, &Source[Start..End]);

			Pos = End;

			State.RegexAllowed = false;

			State.Declaration = Declaration::None;

			continue;
		}

		// Identifiers, keywords, types and declaration names.
		if let Some(Char) = Source[Pos..].chars().next() {
			if Scan::IsIdentifierStart(Char) {
				let WordEnd = Scan::IdentifierEnd(Source, Pos);

				let Word = &Source[Pos..WordEnd];

				Pos = WordEnd;

				LexWord(Source, Word, WordEnd, Spec, Sink, State);

				continue;
			}
		}

		// `::`, `:=` and multi-character `:`/`=` runs are operators.
		if Byte == b':'
			&& Bytes
				.get(Pos + 1)
				.is_some_and(|Next| *Next == b':' || *Next == b'=')

		{
			let mut End = Pos + 1;

			while End < Length && matches!(Bytes[End], b':' | b'=') {
				End += 1;
			}

			Sink.PushScope(Scope::Operator, &Source[Start..End]);

			Pos = End;

			State.RegexAllowed = true;

			State.Declaration = Declaration::None;

			continue;
		}

		// `..` / `...` are operators; a single `.` is punctuation.
		if Byte == b'.' && Bytes.get(Pos + 1) == Some(&b'.') {
			let mut End = Pos + 1;

			while End < Length && Bytes[End] == b'.' {
				End += 1;
			}

			Sink.PushScope(Scope::Operator, &Source[Start..End]);

			Pos = End;

			State.RegexAllowed = true;

			State.Declaration = Declaration::None;

			continue;
		}

		// Operator runs (`==`, `=>`, `->`, `+=`, `&&`, ...).
		if Scan::IsOperatorByte(Byte) {
			let mut End = Pos + 1;

			while End < Length && Scan::IsOperatorByte(Bytes[End]) {
				End += 1;
			}

			Sink.PushScope(Scope::Operator, &Source[Start..End]);

			Pos = End;

			State.RegexAllowed = true;

			State.Declaration = Declaration::None;

			continue;
		}

		// Punctuation, with brace-depth tracking inside template expressions.
		if Scan::IsPunctuationByte(Byte) {
			if Byte == b'}' && StopAtBrace {
				if State.BraceDepth == 0 {
					Sink.PushScope(
						Scope::Punctuation,

						&Source[Start..Start + 1],
					);

					return Start + 1;
				}

				State.BraceDepth -= 1;
			}

			if Byte == b'{' && StopAtBrace {
				State.BraceDepth += 1;
			}

			Sink.PushScope(Scope::Punctuation, &Source[Start..Start + 1]);

			Pos = Start + 1;

			State.Declaration = Declaration::None;

			State.RegexAllowed = !matches!(Byte, b')' | b']');

			continue;
		}

		// Any other character (control characters, stray symbols): default.
		let End = Scan::NextBoundary(Source, Pos);

		Sink.PushScope(Scope::Default, &Source[Start..End]);

		Pos = End;

		State.Declaration = Declaration::None;
	}

	Pos
}

/// Classifies one identifier word and updates `State`.
fn LexWord(
	Source:&str,

	Word:&str,

	WordEnd:usize,

	Spec:&'static Spec,

	Sink:&mut Sink,

	State:&mut State,
) {

	let CaseInsensitive = Spec.CaseInsensitive;

	if State.Declaration == Declaration::Function {
		State.Declaration = Declaration::None;

		State.RegexAllowed = false;

		Sink.PushScope(Scope::Function, Word);

		return;
	}

	if State.Declaration == Declaration::Type {
		State.Declaration = Declaration::None;

		State.RegexAllowed = false;

		Sink.PushScope(Scope::Type, Word);

		return;
	}

	let IsFunctionKeyword =
		Scan::ContainsWord(Spec.FunctionKeywords, Word, CaseInsensitive);

	let IsTypeKeyword =
		Scan::ContainsWord(Spec.TypeKeywords, Word, CaseInsensitive);

	let IsKeyword = Scan::ContainsWord(Spec.Keywords, Word, CaseInsensitive);

	let IsType = Scan::ContainsWord(Spec.Types, Word, CaseInsensitive);

	let IsConstant = Scan::ContainsWord(Spec.Constants, Word, CaseInsensitive);

	if IsFunctionKeyword {
		State.Declaration = Declaration::Function;

		State.RegexAllowed = true;

		Sink.PushScope(Scope::Keyword, Word);

		return;
	}

	if IsTypeKeyword {
		State.Declaration = Declaration::Type;

		State.RegexAllowed = true;

		Sink.PushScope(Scope::Keyword, Word);

		return;
	}

	if IsKeyword {
		State.Declaration = Declaration::None;

		State.RegexAllowed = KeywordAllowsRegex(Word);

		Sink.PushScope(Scope::Keyword, Word);

		return;
	}

	if IsType {
		State.Declaration = Declaration::None;

		State.RegexAllowed = false;

		Sink.PushScope(Scope::Type, Word);

		return;
	}

	if IsConstant {
		State.Declaration = Declaration::None;

		State.RegexAllowed = false;

		Sink.PushScope(Scope::Constant, Word);

		return;
	}

	State.Declaration = Declaration::None;

	State.RegexAllowed = false;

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

	// Macro invocations (`println!(...)`, `vec![...]`, `format!{...}`): the
	// identifier before `!` is a function-like name. `!=` is excluded.
	if Next == Some(b'!') {
		if let Some(Index) = Scan::NextNonWhitespaceIndex(Source, WordEnd) {
			if Source.as_bytes().get(Index + 1).copied() != Some(b'=') {
				if let Some(After) = Scan::NextNonWhitespace(Source, Index + 1)

				{
					if matches!(After, b'(' | b'[' | b'{') {
						Sink.PushScope(Scope::FunctionCall, Word);

						return;
					}
				}
			}
		}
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

/// Whether a keyword leaves the parser in a position where `/` starts a regex.
fn KeywordAllowsRegex(Word:&str) -> bool {

	!matches!(Word, "this" | "super" | "true" | "false" | "null" | "undefined")
}

/// Detects a Rust raw-string prefix at `Pos`: optional `b`/`c`, `r`, zero or
/// more `#`, then `"`. Returns `(prefix length including the opening quote,
/// hash count)`.
fn RustRawPrefix(Source:&str, Pos:usize) -> Option<(usize, usize)> {

	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Cursor = Pos;

	if Cursor < Length && (Bytes[Cursor] == b'b' || Bytes[Cursor] == b'c') {
		Cursor += 1;
	}

	if Cursor >= Length || Bytes[Cursor] != b'r' {
		return None;
	}

	Cursor += 1;

	let mut Hashes = 0usize;

	while Cursor < Length && Bytes[Cursor] == b'#' {
		Hashes += 1;

		Cursor += 1;
	}

	if Cursor < Length && Bytes[Cursor] == b'"' {
		Some((Cursor - Pos + 1, Hashes))
	} else {
		None
	}
}

/// End index of a Rust raw string whose content starts at `Start` and closes
/// with `"` followed by `Hashes` `#` characters; unterminated runs to EOF.
fn RustRawEnd(Source:&str, Start:usize, Hashes:usize) -> usize {

	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = Start;

	while Pos < Length {
		if Bytes[Pos] == b'"' {
			let mut Matched = true;

			let mut Index = 0usize;

			while Index < Hashes {
				if Bytes.get(Pos + 1 + Index) != Some(&b'#') {
					Matched = false;

					break;
				}

				Index += 1;
			}

			if Matched {
				return Pos + 1 + Hashes;
			}
		}

		Pos += 1;
	}

	Length
}

/// Lexes a Rust `'...'` char literal or `'a` lifetime starting at `Start`.
fn LexRustQuote(Source:&str, Start:usize, Sink:&mut Sink) -> usize {

	let Bytes = Source.as_bytes();

	if Start + 1 < Bytes.len() {
		if let Some(NextChar) = Source[Start + 1..].chars().next() {
			if Scan::IsIdentifierStart(NextChar) {
				let WordEnd = Scan::IdentifierEnd(Source, Start + 1);

				if Bytes.get(WordEnd) == Some(&b'\'') {
					return LexQuoted(
						Source, Start, b'\'', false, true, false, Sink,
					);
				}

				Sink.PushScope(Scope::Type, &Source[Start..WordEnd]);

				return WordEnd;
			}
		}
	}

	LexQuoted(Source, Start, b'\'', false, true, false, Sink)
}

/// Lexes a C# verbatim string whose opening quote is at `QuotePos`; `""`
/// inside is an escaped quote and newlines are allowed.
fn LexVerbatim(Source:&str, QuotePos:usize, Sink:&mut Sink) -> usize {

	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = QuotePos + 1;

	let mut Segment = QuotePos;

	while Pos < Length {
		if Bytes[Pos] == b'"' {
			if Bytes.get(Pos + 1) == Some(&b'"') {
				Pos += 2;

				continue;
			}

			Pos += 1;

			Sink.PushScope(Scope::String, &Source[Segment..Pos]);

			return Pos;
		}

		Pos = Scan::NextBoundary(Source, Pos);
	}

	if Pos > Segment {
		Sink.PushScope(Scope::String, &Source[Segment..Pos]);
	}

	Pos
}

/// Lexes a single-delimiter string/char literal starting at `QuotePos`.
fn LexQuoted(
	Source:&str,

	QuotePos:usize,

	Quote:u8,

	Multiline:bool,

	BackslashEscapes:bool,

	DoubledClose:bool,

	Sink:&mut Sink,
) -> usize {

	Scan::DelimitedEnd(
		Source,

		QuotePos,

		1,

		if Quote == b'"' { "\"" } else { "'" },

		Multiline,

		BackslashEscapes,

		DoubledClose,

		Scope::String,

		Sink,
	)
}

/// Lexes a JavaScript/TypeScript template literal starting at the backtick
/// `Start`, recursively lexing `${...}` expressions as code.
fn LexTemplate(
	Source:&str,

	Start:usize,

	Language:Language,

	Spec:&'static Spec,

	Sink:&mut Sink,

	Nesting:u32,
) -> usize {

	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = Start + 1;

	let mut Segment = Start;

	while Pos < Length {
		let Byte = Bytes[Pos];

		if Byte == b'\\' {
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

		if Byte == b'`' {
			Pos += 1;

			Sink.PushScope(Scope::String, &Source[Segment..Pos]);

			return Pos;
		}

		if Byte == b'$' && Bytes.get(Pos + 1) == Some(&b'{') {
			if Pos > Segment {
				Sink.PushScope(Scope::String, &Source[Segment..Pos]);
			}

			Sink.PushScope(Scope::Operator, &Source[Pos..Pos + 2]);

			Pos += 2;

			if Nesting < MAX_TEMPLATE_NESTING {
				let mut Inner = State {
					RegexAllowed:true,

					Declaration:Declaration::None,

					BraceDepth:0,
				};

				Pos = LexLoop(
					Source,

					Language,

					Spec,

					Sink,

					Pos,

					&mut Inner,

					Nesting + 1,

					true,
				);
			} else {
				// Nesting budget reached: keep the interpolation text as one
				// string token without recursing.
				let ExprStart = Pos;

				Pos = SkipBalancedBrace(Source, Pos);

				Sink.PushScope(Scope::String, &Source[ExprStart..Pos]);
			}

			Segment = Pos;

			continue;
		}

		Pos = Scan::NextBoundary(Source, Pos);
	}

	if Pos > Segment {
		Sink.PushScope(Scope::String, &Source[Segment..Pos]);
	}

	Pos
}

/// Skips an interpolation body starting just after `${`, returning the index
/// just past the matching `}` (or the source length). Quoted strings and
/// escapes are skipped conservatively; used only at the nesting budget.
fn SkipBalancedBrace(Source:&str, Start:usize) -> usize {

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

		if Byte == b'\'' || Byte == b'"' || Byte == b'`' {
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

/// End index of a JavaScript/TypeScript regex literal starting at `/`, or
/// `None` when no closing `/` exists on the same line.
fn RegexLiteralEnd(Source:&str, Start:usize) -> Option<usize> {

	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = Start + 1;

	let mut InClass = false;

	while Pos < Length {
		let Byte = Bytes[Pos];

		if Byte == b'\\' {
			Pos += 1;

			if Pos < Length {
				Pos = Scan::NextBoundary(Source, Pos);
			}

			continue;
		}

		if Byte == b'\n' || Byte == b'\r' {
			return None;
		}

		if Byte == b'[' {
			InClass = true;

			Pos += 1;

			continue;
		}

		if Byte == b']' {
			InClass = false;

			Pos += 1;

			continue;
		}

		if Byte == b'/' && !InClass {
			Pos += 1;

			while Pos < Length && Bytes[Pos].is_ascii_alphabetic() {
				Pos += 1;
			}

			return Some(Pos);
		}

		Pos = Scan::NextBoundary(Source, Pos);
	}

	None
}

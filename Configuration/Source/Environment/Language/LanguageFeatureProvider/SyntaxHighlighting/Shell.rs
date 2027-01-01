//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Shell: POSIX shell lexer
//!
//! ## Contract
//!
//! - `Fn(Source, Sink)` tokenizes shell scripts: `#` comments (only at a word
//!   start), single-quoted raw strings, double-quoted strings and backtick
//!   command substitutions with `\` escapes, `$NAME`/`${NAME}`/`$1`/`$?`/`$@`
//!   variable references, keywords, builtins, constants, function declarations
//!   (`function name`), calls (`name(`), numbers and operators.
//! - Inside double quotes and backticks, `$...` references are emitted as
//!   `Variable` tokens between `String`/`Escape` segments.
//! - An unterminated quote runs to the end of the source; a `#` that is not at
//!   a word start (for example `foo#bar`) stays part of the word.
//! - `MUST` advance by whole UTF-8 characters and never panic on incomplete or
//!   arbitrary Unicode input.

use super::{Scan, Sink::Sink, Theme::Scope};

/// Pending declaration context for the next identifier.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Declaration {

	/// No pending declaration.
	None,

	/// The next word is a function name after `function`.
	Function,
}

/// Mutable lexer state.
struct State {

	/// Pending `function` declaration.
	Declaration:Declaration,
}

/// Tokenizes `Source` as shell.
pub fn Fn(Source:&str, Sink:&mut Sink) {

	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = 0usize;

	let mut State = State { Declaration:Declaration::None };

	while Pos < Length {
		let Start = Pos;

		let Byte = Bytes[Pos];

		// Whitespace.
		if Scan::IsWhitespaceByte(Byte) {
			let mut End = Pos + 1;

			while End < Length && Scan::IsWhitespaceByte(Bytes[End]) {
				End += 1;
			}

			Sink.PushScope(Scope::Default, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Comments only at a word start.
		if Byte == b'#' && HashStartsComment(Source, Pos) {
			let End = Scan::LineEnd(Source, Pos);

			Sink.PushScope(Scope::Comment, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Single-quoted raw string.
		if Byte == b'\'' {
			let End = Scan::DelimitedEnd(
				Source,

				Pos,

				1,

				"'",

				true,

				false,

				false,

				Scope::String,

				Sink,
			);

			Pos = End;

			State.Declaration = Declaration::None;

			continue;
		}

		// Double-quoted string with escapes and `$...` references.
		if Byte == b'"' {
			let End = LexQuoted(Source, Pos, b'"', Sink);

			Pos = End;

			State.Declaration = Declaration::None;

			continue;
		}

		// Backtick command substitution.
		if Byte == b'`' {
			let End = LexQuoted(Source, Pos, b'`', Sink);

			Pos = End;

			State.Declaration = Declaration::None;

			continue;
		}

		// `$NAME`, `${NAME}`, `$1`, `$?`, ...
		if Byte == b'$' {
			if let Some(End) = DollarEnd(Source, Pos) {
				Sink.PushScope(Scope::Variable, &Source[Start..End]);

				Pos = End;

				State.Declaration = Declaration::None;

				continue;
			}
		}

		// Numbers.
		if Byte.is_ascii_digit() {
			let End = Scan::NumberEnd(Source, Pos, false);

			Sink.PushScope(Scope::Number, &Source[Start..End]);

			Pos = End;

			State.Declaration = Declaration::None;

			continue;
		}

		// Words (commands, keywords, variables).
		if let Some(Char) = Source[Pos..].chars().next() {
			if Scan::IsIdentifierStart(Char) && Char != '$' {
				let WordEnd = WordEnd(Source, Pos);

				let Word = &Source[Pos..WordEnd];

				Pos = WordEnd;

				LexWord(Source, Word, WordEnd, Sink, &mut State);

				continue;
			}
		}

		// Backslash escapes outside quotes.
		if Byte == b'\\' {
			let EscapeStart = Pos;

			Pos += 1;

			if Pos < Length {
				Pos = Scan::NextBoundary(Source, Pos);
			}

			Sink.PushScope(Scope::Escape, &Source[EscapeStart..Pos]);

			State.Declaration = Declaration::None;

			continue;
		}

		// Operators.
		if IsShellOperatorByte(Byte) {
			let mut End = Pos + 1;

			while End < Length && IsShellOperatorByte(Bytes[End]) {
				End += 1;
			}

			Sink.PushScope(Scope::Operator, &Source[Start..End]);

			Pos = End;

			State.Declaration = Declaration::None;

			continue;
		}

		// Punctuation.
		if matches!(
			Byte,

			b'(' | b')' | b'{' | b'}' | b'[' | b']' | b',' | b':' | b'.'
		) {
			Sink.PushScope(Scope::Punctuation, &Source[Start..Start + 1]);

			Pos = Start + 1;

			State.Declaration = Declaration::None;

			continue;
		}

		// Any other character: default.
		let End = Scan::NextBoundary(Source, Pos);

		Sink.PushScope(Scope::Default, &Source[Start..End]);

		Pos = End;

		State.Declaration = Declaration::None;
	}
}

/// Whether `#` at `Pos` starts a comment: at the start of the source or after
/// whitespace or a shell command separator.
fn HashStartsComment(Source:&str, Pos:usize) -> bool {

	if Pos == 0 {
		return true;
	}

	let Previous = Source.as_bytes()[Pos - 1];

	Scan::IsWhitespaceByte(Previous)

		|| matches!(Previous, b';' | b'|' | b'&' | b'(' | b')')
}

/// Whether `Byte` is part of a shell operator run.
fn IsShellOperatorByte(Byte:u8) -> bool {

	matches!(
		Byte,

		b'|' | b'&'
			| b';'
			| b'<'
			| b'>'
			| b'='
			| b'!'
			| b'+'
			| b'-'
			| b'*'
			| b'/'
			| b'%'
			| b'~'
			| b'^'
			| b'?'
	)
}

/// End index of a shell word starting at `Start` (stops at `$`, quotes,
/// operators and punctuation).
fn WordEnd(Source:&str, Start:usize) -> usize {

	let Length = Source.len();

	let mut Pos = Start;

	while Pos < Length {
		let Some(Char) = Source[Pos..].chars().next() else {
			break;
		};

		if Char == '_' || Char.is_alphanumeric() || !Char.is_ascii() {
			Pos += Char.len_utf8();
		} else {
			break;
		}
	}

	Pos
}

/// Classifies one shell word.
fn LexWord(
	Source:&str,

	Word:&str,

	WordEnd:usize,

	Sink:&mut Sink,

	State:&mut State,
) {

	if State.Declaration == Declaration::Function {
		State.Declaration = Declaration::None;

		Sink.PushScope(Scope::Function, Word);

		return;
	}

	if Word == "function" {
		State.Declaration = Declaration::Function;

		Sink.PushScope(Scope::Keyword, Word);

		return;
	}

	if Scan::ContainsWord(
		{
			let Eliminated:&[&str] = &["true", "false"];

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
			let Eliminated:&[&str] = &[
				"if", "then", "else", "elif", "fi", "for", "while", "until",
				"do", "done", "case", "esac", "in", "function", "select",
				"time", "coproc", "return", "exit", "break", "continue",
				"local", "export", "readonly", "declare", "typeset", "unset",
				"shift", "trap", "set", "eval", "exec", "source", "alias",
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
			let Eliminated:&[&str] = &[
				"echo", "printf", "read", "cd", "pwd", "pushd", "popd", "dirs",
				"type", "hash", "command", "builtin", "let", "expr", "test",
				"true", "false", "umask", "ulimit", "wait", "jobs", "fg", "bg",
				"kill", "getopts",
			];

			Eliminated
		},

		Word,

		false,
	) {
		Sink.PushScope(Scope::FunctionCall, Word);

		return;
	}

	if Scan::IsConstantName(Word) {
		Sink.PushScope(Scope::Constant, Word);

		return;
	}

	if Scan::NextNonWhitespace(Source, WordEnd) == Some(b'(') {
		Sink.PushScope(Scope::Function, Word);

		return;
	}

	Sink.PushScope(Scope::Variable, Word);
}

/// End index of a `$...` reference starting at `Pos`, or `None` when the `$`
/// is not followed by a name, brace, digit or special parameter.
fn DollarEnd(Source:&str, Pos:usize) -> Option<usize> {

	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	if Bytes.get(Pos) != Some(&b'$') {
		return None;
	}

	let Next = *Bytes.get(Pos + 1)?;

	if Next == b'{' {
		let mut Cursor = Pos + 2;

		while Cursor < Length && Bytes[Cursor] != b'}' && Bytes[Cursor] != b'\n'
		{
			Cursor = Scan::NextBoundary(Source, Cursor);
		}

		if Cursor < Length && Bytes[Cursor] == b'}' {
			return Some(Cursor + 1);
		}

		return Some(Cursor);
	}

	if Next.is_ascii_alphabetic() || Next == b'_' {
		let mut Cursor = Pos + 2;

		while Cursor < Length
			&& (Bytes[Cursor].is_ascii_alphanumeric() || Bytes[Cursor] == b'_')

		{
			Cursor += 1;
		}

		return Some(Cursor);
	}

	if Next.is_ascii_digit()

		|| matches!(Next, b'?' | b'#' | b'@' | b'*' | b'!' | b'$' | b'-')

	{
		return Some(Pos + 2);
	}

	None
}

/// Lexes a double-quoted or backtick shell segment starting at `Start`
/// (whose byte is `Close`), splitting out escapes and `$...` references.
fn LexQuoted(Source:&str, Start:usize, Close:u8, Sink:&mut Sink) -> usize {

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
				Pos = Scan::NextBoundary(Source, Pos);
			}

			Sink.PushScope(Scope::Escape, &Source[EscapeStart..Pos]);

			Segment = Pos;

			continue;
		}

		if Byte == b'$' {
			if let Some(End) = DollarEnd(Source, Pos) {
				if Pos > Segment {
					Sink.PushScope(Scope::String, &Source[Segment..Pos]);
				}

				Sink.PushScope(Scope::Variable, &Source[Pos..End]);

				Pos = End;

				Segment = Pos;

				continue;
			}
		}

		if Byte == Close {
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

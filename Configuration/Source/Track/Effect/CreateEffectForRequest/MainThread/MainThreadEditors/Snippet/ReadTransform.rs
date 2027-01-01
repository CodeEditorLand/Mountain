//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::Snippet::ReadTransform: transform syntax reader
//!
//! ## Contract
//!
//! - `Fn(&[char], usize) -> (String, String, String, usize)`: reads the body of
//!   a `${name/regex/format/options}` transform starting at the first character
//!   after the `/` that follows the variable name and returns `(regex, format,
//!   options, index after the closing '}')`.
//! - The regex segment ends at the first unescaped `/`; a `\/` escape becomes a
//!   literal `/` while every other backslash sequence is preserved for the
//!   regex engine. The format segment ends at the first unescaped `/` at brace
//!   depth zero, so `${1:/upcase}` inside the format is kept intact. The
//!   options segment ends at `}`.
//!
//! ## Limits
//!
//! - A missing `/` or `}` terminator consumes to the end of the snippet and
//!   yields empty trailing segments; the caller then expands an empty transform
//!   rather than failing the whole snippet.
//! - Only `{}` nesting is tracked in the format segment; other bracket types
//!   are literal text.

/// Reads one transform body into its regex, format and options segments.
pub fn Fn(Chars: &[char], Start: usize) -> (String, String, String, usize) {
	let (Regex, AfterRegex) = ReadRegex(Chars, Start);

	let (Format, AfterFormat) = ReadFormat(Chars, AfterRegex);

	let (Options, End) = ReadOptions(Chars, AfterFormat);

	(Regex, Format, Options, End)
}

/// Reads the regex segment up to the first unescaped `/`.
fn ReadRegex(Chars: &[char], Start: usize) -> (String, usize) {
	let mut Out = String::new();

	let mut Index = Start;

	while Index < Chars.len() {
		let Char = Chars[Index];

		if Char == '\\' && Index + 1 < Chars.len() {
			let Next = Chars[Index + 1];

			if Next == '/' {
				Out.push('/');
			} else {
				Out.push('\\');

				Out.push(Next);
			}

			Index += 2;

			continue;
		}

		if Char == '/' {
			return (Out, Index + 1);
		}

		Out.push(Char);

		Index += 1;
	}

	(Out, Index)
}

/// Reads the format segment up to the first unescaped `/` outside `${...}`.
fn ReadFormat(Chars: &[char], Start: usize) -> (String, usize) {
	let mut Out = String::new();

	let mut Index = Start;

	let mut Depth = 0usize;

	while Index < Chars.len() {
		let Char = Chars[Index];

		if Char == '\\' && Index + 1 < Chars.len() {
			Out.push('\\');

			Out.push(Chars[Index + 1]);

			Index += 2;

			continue;
		}

		if Char == '{' {
			Depth += 1;
		} else if Char == '}' && Depth > 0 {
			Depth -= 1;
		} else if Char == '/' && Depth == 0 {
			return (Out, Index + 1);
		}

		Out.push(Char);

		Index += 1;
	}

	(Out, Index)
}

/// Reads the options segment up to the closing `}`.
fn ReadOptions(Chars: &[char], Start: usize) -> (String, usize) {
	let mut Out = String::new();

	let mut Index = Start;

	while Index < Chars.len() {
		let Char = Chars[Index];

		if Char == '}' {
			return (Out, Index + 1);
		}

		Out.push(Char);

		Index += 1;
	}

	(Out, Index)
}

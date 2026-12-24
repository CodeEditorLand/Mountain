//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::Snippet::ReadSnippetUntil: snippet text reader

/// Reads snippet text until `Terminator`, honoring backslash escapes and
/// (for `}`) one level of nested braces. Returns the text and the index after
/// the terminator.
pub fn Fn(
	Chars:&[char],

	Start:usize,

	Terminator:char,
) -> (String, usize) {
	let mut Out = String::new();

	let mut Index = Start;

	let mut Depth = 0usize;

	while Index < Chars.len() {
		let Char = Chars[Index];

		if Char == '\\' && Index + 1 < Chars.len() {
			Out.push(Chars[Index + 1]);

			Index += 2;

			continue;
		}

		if Terminator == '}' && Char == '{' {
			Depth += 1;

			Out.push(Char);

			Index += 1;

			continue;
		}

		if Char == Terminator {
			if Depth == 0 {
				return (Out, Index + 1);
			}

			Depth -= 1;

			Out.push(Char);

			Index += 1;

			continue;
		}

		Out.push(Char);

		Index += 1;
	}

	(Out, Index)
}

//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::Snippet::ExpandSnippet: snippet text expansion

/// Expands a snippet string into plain text. Placeholders become their
/// default text, choices their first option, known variables their value and
/// unknown braced variables empty text. Escaped characters are emitted
/// literally.
pub fn Fn(
	Snippet: &str,

	Context: &SnippetContext::MainThreadEditorsSnippetContext,
) -> String {
	let Chars: Vec<char> = Snippet.chars().collect();

	let mut Out = String::new();

	let mut Index = 0usize;

	while Index < Chars.len() {
		let Char = Chars[Index];

		if Char == '\\' && Index + 1 < Chars.len() {
			Out.push(Chars[Index + 1]);

			Index += 2;

			continue;
		}

		if Char != '$' {
			Out.push(Char);

			Index += 1;

			continue;
		}

		let Next = Chars.get(Index + 1).copied();

		if matches!(Next, Some(Each) if Each.is_ascii_digit()) {
			Index += 2;

			while Index < Chars.len() && Chars[Index].is_ascii_digit() {
				Index += 1;
			}

			continue;
		}

		if Next == Some('{') {
			let (Text, End) =
				super::ExpandSnippetBraced::Fn(&Chars, Index + 2, Context);

			Out.push_str(&Text);

			Index = End;

			continue;
		}

		if matches!(Next, Some(Each) if Each.is_ascii_alphabetic() || Each == '_')
		{
			let mut End = Index + 1;

			while End < Chars.len()
				&& (Chars[End].is_ascii_alphanumeric() || Chars[End] == '_')
			{
				End += 1;
			}

			let Name: String = Chars[Index + 1..End].iter().collect();

			match super::ExpandSnippetVariable::Fn(&Name, Context) {
				Some(Value) => Out.push_str(&Value),

				None => {
					// Leave an unknown bare `$NAME` literal so shell-style
					// text in a snippet is not silently dropped.
					Out.push('$');

					Out.push_str(&Name);
				},
			}

			Index = End;

			continue;
		}

		Out.push('$');

		Index += 1;
	}

	Out
}

use super::super::SnippetContext;

//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::Snippet::ExpandSnippetBraced: braced snippet placeholder expansion

/// Expands the braced body of `${...}` starting after the opening brace.
pub fn Fn(
	Chars:&[char],

	Start:usize,

	Context:&SnippetContext::Struct,
) -> (String, usize) {

	let mut Index = Start;

	while Index < Chars.len()

		&& (Chars[Index].is_ascii_alphanumeric() || Chars[Index] == '_')

	{
		Index += 1;
	}

	let Name:String = Chars[Start..Index].iter().collect();

	let Some(Next) = Chars.get(Index).copied() else {
		return (String::new(), Index);
	};

	match Next {
		'}' => {
			(
				super::ExpandSnippetVariable::Fn(&Name, Context)
					.unwrap_or_default(),

				Index + 1,
			)
		},

		':' => {
			let (Default, End) =
				super::ReadSnippetUntil::Fn(Chars, Index + 1, '}');

			match super::ExpandSnippetVariable::Fn(&Name, Context) {
				Some(Value) => (Value, End),

				None => (super::ExpandSnippet::Fn(&Default, Context), End),
			}
		},

		'|' => {
			let (Choices, End) =
				super::ReadSnippetUntil::Fn(Chars, Index + 1, '|');

			let First = Choices.split(',').next().unwrap_or("").to_string();

			let End = if Chars.get(End) == Some(&'}') { End + 1 } else { End };

			(super::ExpandSnippet::Fn(&First, Context), End)
		},

		'/' => {
			let (_, End) = super::ReadSnippetUntil::Fn(Chars, Index + 1, '}');

			(String::new(), End)
		},

		_ => (String::new(), Index + 1),
	}
}

use super::super::SnippetContext;

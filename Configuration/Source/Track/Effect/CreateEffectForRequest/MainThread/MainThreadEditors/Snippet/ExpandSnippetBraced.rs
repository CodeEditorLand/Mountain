//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::Snippet::ExpandSnippetBraced: braced snippet placeholder expansion

/// Expands the braced body of `${...}` starting after the opening brace.
pub fn Fn(
	Chars:&[char],

	Start:usize,

	Context:&SnippetContext::MainThreadEditorsSnippetContext,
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
			let (First, End) = ReadFirstChoice(Chars, Index + 1);

			(super::ExpandSnippet::Fn(&First, Context), End)
		},

		'/' => {
			let (Regex, Format, Options, End) =
				super::ReadTransform::Fn(Chars, Index + 1);

			let Value = super::ExpandSnippetVariable::Fn(&Name, Context)
				.unwrap_or_default();

			(
				super::TransformSnippet::Fn(&Value, &Regex, &Format, &Options),

				End,
			)
		},

		_ => (String::new(), Index + 1),
	}
}

/// Reads the first choice of a `${name|a,b,c|}` placeholder, honoring
/// backslash-escaped `,`, `|` and `\`, and returns it with the index after the
/// closing `|` (and `}` when present).
fn ReadFirstChoice(Chars:&[char], Start:usize) -> (String, usize) {

	let mut Out = String::new();

	let mut Index = Start;

	let mut InFirst = true;

	while Index < Chars.len() {
		let Char = Chars[Index];

		if Char == '\\' && Index + 1 < Chars.len() {
			if InFirst {
				Out.push(Chars[Index + 1]);
			}

			Index += 2;

			continue;
		}

		if Char == '|' {
			Index += 1;

			if Chars.get(Index) == Some(&'}') {
				Index += 1;
			}

			return (Out, Index);
		}

		if Char == ',' {
			InFirst = false;

			Index += 1;

			continue;
		}

		if InFirst {
			Out.push(Char);
		}

		Index += 1;
	}

	(Out, Index)
}

use super::super::SnippetContext;

#[cfg(test)]
mod Test {
	/// Escaped commas stay inside the first choice and transforms run on the
	/// variable value.
	#[test]
	fn Expands_Choices_And_Transforms() {
		let Context = super::super::super::SnippetContext::MainThreadEditorsSnippetContext::FromURI(
			"file:///work/demo.ts",
		);

		let Choices:Vec<char> = "1|one\\,two,three|}".chars().collect();

		let (Text, End) = super::Fn(&Choices, 0, &Context);

		assert_eq!(Text, "one,two");

		assert_eq!(End, Choices.len());

		let Transform:Vec<char> =
			r"TM_FILENAME/(.*)\..+$/${1:/upcase}/".chars().collect();

		let (Text, End) = super::Fn(&Transform, 0, &Context);

		assert_eq!(Text, "DEMO");

		assert_eq!(End, Transform.len());

		assert_eq!(
			super::super::ExpandSnippet::Fn(
				"${TM_FILENAME/(.*)\\..+$/$1/}",

				&Context
			),

			"demo"
		);
	}
}

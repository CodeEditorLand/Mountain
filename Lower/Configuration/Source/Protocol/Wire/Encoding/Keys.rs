//! # Protocol::Wire::Encoding::Keys: collect "key": pairs at any depth.

/// Collect `"key":` pairs at any depth.
pub(crate) fn Fn(Tokens:&[proc_macro2::TokenTree], Out:&mut Vec<String>) {

	let mut Index = 0;

	while Index < Tokens.len() {
		match &Tokens[Index] {
			proc_macro2::TokenTree::Group(Group) => {
				Fn(
					&{
						let Eliminated:Vec<proc_macro2::TokenTree> =
							Group.stream().into_iter().collect();

						Eliminated
					},

					Out,
				);
			},

			proc_macro2::TokenTree::Literal(Literal) => {
				let Text = Literal.to_string();

				match (
					matches!(
						Tokens.get(Index + 1),

						Some(proc_macro2::TokenTree::Punct(Punct)) if Punct.as_char() == ':'
					),

					Text.len() > 1,

					Text.starts_with('"'),

					Text.ends_with('"'),
				) {
					(true, true, true, true) => {
						Out.push(Text[1..Text.len() - 1].to_string());
					},

					_ => {},
				}
			},

			_ => {},
		}

		Index += 1;
	}
}

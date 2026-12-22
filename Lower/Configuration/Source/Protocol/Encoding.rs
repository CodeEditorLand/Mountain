//! # Protocol::Encoding: the keys one wire representation emits
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<Vec<String>, Vec<String>>`: parses
//!   `MetadataEncoding.rs` through `Track::Read`, walks every macro invocation
//!   token tree at any depth, and returns string-literal keys followed by `:`
//!   in source order.
//! - `MUST` count only a string literal token followed by `:`; nested groups
//!   are descended into.
//! - Refuses an unreadable or unparseable file (`Track::Read` `Result`) and no
//!   key found (mechanism: `match` on the empty list).
//!
//! ## Limits
//!
//! - Token scan, not a full parser: it reads every macro invocation, not only
//!   `json!`, and may include keys that are not part of an object literal.
//! - Does not verify that the keys match a decoder or that values match.

use std::path::Path;

/// The encoder, relative to Mountain's root.
pub const SOURCE:&str = "Configuration/Source/IPC/WindServiceHandlers/\
                         Utilities/MetadataEncoding.rs";

/// The keys the encoder emits, in source order.
///
/// # Errors
///
/// Returns the error from `Track::Read` when the file cannot be read or
/// parsed, or a message when no key is found.
pub fn Fn(Root:&Path) -> Result<Vec<String>, Vec<String>> {

	let Parsed = crate::Track::Read::Fn(&Root.join(SOURCE))?;

	let mut Keys:Vec<String> = Vec::new();

	syn::visit::Visit::visit_file(&mut Found { Keys:&mut Keys }, &Parsed);

	match Keys.is_empty() {
		true => Err(vec![format!("`{SOURCE}` states no key")]),

		false => Ok(Keys),
	}
}

/// The keys a walk collects.
struct Found<'a> {

	/// Keys collected in source order.
	Keys:&'a mut Vec<String>,
}

impl<'ast> syn::visit::Visit<'ast> for Found<'_> {

	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
		Keys(
			&{
				let Eliminated:Vec<proc_macro2::TokenTree> =
					Node.mac.tokens.clone().into_iter().collect();

				Eliminated
			},

			self.Keys,
		);

		syn::visit::visit_expr_macro(self, Node);
	}
}

/// Collect `"key":` pairs at any depth.
fn Keys(Tokens:&[proc_macro2::TokenTree], Out:&mut Vec<String>) {

	let mut Index = 0;

	while Index < Tokens.len() {
		match &Tokens[Index] {
			proc_macro2::TokenTree::Group(Group) => {
				Keys(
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

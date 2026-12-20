//! # Protocol::Codec: the keys a handler reads off the wire
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<Vec<String>, Vec<String>>`: parses the handler file
//!   through `Track::Read` and returns, in first-seen order without repeats,
//!   the literal keys of `Parameters.get("<key>")` calls and the field names of
//!   `Parameters.<field>` accesses.
//! - `MUST` count only a literal first argument to `.get` and a receiver named
//!   `Parameters`.
//! - Refuses an unreadable or unparseable file (mechanism: `Result` from
//!   `Track::Read`) and a handler that reads no key (mechanism: `match` on the
//!   empty list).
//!
//! ## Limits
//!
//! - Does not include dynamic keys or reads through another receiver.
//! - Does not check that the keys match an upstream parameter list.
//! - Records field-access names as written, without type or value checks.

use std::path::Path;

use quote::ToTokens;

/// The handler whose codec is read, relative to Mountain's root.
pub const SOURCE:&str = "Configuration/Source/Track/Effect/\
                         CreateEffectForRequest/LanguageFeatures.rs";

/// The keys the handler reads.
///
/// # Errors
///
/// Returns the error from `Track::Read` when the file cannot be read or
/// parsed, or a message when the handler reads no parameter key.
pub fn Fn(Root:&Path) -> Result<Vec<String>, Vec<String>> {
	let Parsed = crate::Track::Read::Fn(&Root.join(SOURCE))?;

	let mut Keys:Vec<String> = Vec::new();

	syn::visit::Visit::visit_file(&mut Found { Keys:&mut Keys }, &Parsed);

	match Keys.is_empty() {
		true => Err(vec![format!("`{SOURCE}` reads no parameter key")]),

		false => Ok(Keys),
	}
}

/// The keys a walk collects.
struct Found<'a> {
	/// Keys collected in first-seen order.
	Keys:&'a mut Vec<String>,
}

impl<'ast> syn::visit::Visit<'ast> for Found<'_> {
	fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
		let Receiver = match &*Node.receiver {
			syn::Expr::Path(Each) => Each.path.is_ident("Parameters"),

			_ => false,
		};

		let Key =
			match (Node.method == "get", Node.args.len(), Node.args.first()) {
				(true, 1, Some(syn::Expr::Lit(Each))) => {
					match &Each.lit {
						syn::Lit::Str(Value) => Some(Value.value()),

						_ => None,
					}
				},

				_ => None,
			};

		match (Receiver, Key) {
			(true, Some(Key)) => {
				match self.Keys.iter().any(|Each| *Each == Key) {
					true => {},

					false => self.Keys.push(Key),
				}
			},

			_ => {},
		}

		syn::visit::visit_expr_method_call(self, Node);
	}

	fn visit_expr_field(&mut self, Node:&'ast syn::ExprField) {
		// `Parameters.get` is a method call, but a field access on the same
		// binding is still a codec read; record it so a rename is visible.
		let Receiver = match &*Node.base {
			syn::Expr::Path(Each) => Each.path.is_ident("Parameters"),

			_ => false,
		};

		match Receiver {
			true => {
				let Text = Node.member.to_token_stream().to_string();

				match self.Keys.iter().any(|Each| *Each == Text) {
					true => {},

					false => self.Keys.push(Text),
				}
			},

			false => {},
		}

		syn::visit::visit_expr_field(self, Node);
	}
}

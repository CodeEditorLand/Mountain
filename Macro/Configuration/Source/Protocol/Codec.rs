//! # Protocol::Codec: the keys a handler reads off the wire
//!
//! ## What this is
//!
//! The `Parameters.get("<key>")` calls one handler makes, in source order,
//! without repeats.
//!
//! ## Why it exists
//!
//! A registration's binding has two halves: what it represents upstream, and
//! what it accepts on the wire. The second half is the codec, and it is stated
//! only inside the handler. Reading it turns "the wire carries an options bag"
//! from a claim into a fact with a list - and it is what decides whether an
//! upstream parameter that the selector/provider pair does not cover can travel
//! at all.
//!
//! ## What it refuses
//!
//! - A guessed key: only a literal argument to `Parameters.get` is a key.
//! - A different receiver: `Other.get("x")` is not this handler's codec.
//! - A silent empty answer: a handler that reads no key is an error, not an
//!   empty codec.

use std::path::Path;

use quote::ToTokens;

/// The handler whose codec is read, relative to Mountain's root.
pub const SOURCE:&str = "Configuration/Source/Track/Effect/\
                         CreateEffectForRequest/LanguageFeatures.rs";

/// The keys the handler reads.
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

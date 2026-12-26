//! # Protocol::Wire::Codec::Found::ImplVisit: the syn visitor for one handler.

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

		match match &*Node.base {
			syn::Expr::Path(Each) => Each.path.is_ident("Parameters"),

			_ => false,
		} {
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

use quote::ToTokens;

use super::Struct::Struct as Found;

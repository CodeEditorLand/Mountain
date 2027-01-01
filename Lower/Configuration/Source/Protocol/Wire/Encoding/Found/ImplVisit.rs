//! # Protocol::Wire::Encoding::Found::ImplVisit: the syn visitor for one encoder.

impl<'ast> syn::visit::Visit<'ast> for Found<'_> {
	fn visit_expr_macro(&mut self, Node: &'ast syn::ExprMacro) {
		Keys(
			&{
				let Eliminated: Vec<proc_macro2::TokenTree> =
					Node.mac.tokens.clone().into_iter().collect();

				Eliminated
			},
			self.Keys,
		);

		syn::visit::visit_expr_macro(self, Node);
	}
}

use super::{super::Keys::Fn as Keys, Struct::EncodingFoundRow as Found};

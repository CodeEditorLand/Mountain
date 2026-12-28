//! # Protocol::Wire::Event::Collector::ImplVisit: the syn visitor for literal .emit calls.

impl<'ast> syn::visit::Visit<'ast> for Collector<'_> {

	fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
		let Literal = match (Node.method == "emit", Node.args.first()) {
			(true, Some(syn::Expr::Lit(Each))) => {
				match &Each.lit {
					syn::Lit::Str(Value) => Some(Value.value()),

					_ => None,
				}
			},

			_ => None,
		};

		match Literal {
			Some(Each) => {
				self.Names.insert(Each);
			},

			None => {},
		}

		syn::visit::visit_expr_method_call(self, Node);
	}
}

use bbtree::unsync::BBTreeSet;

use super::Struct::Struct as Collector;

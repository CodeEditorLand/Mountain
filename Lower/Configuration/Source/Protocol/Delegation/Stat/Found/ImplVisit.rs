//! # Protocol::Delegation::Stat::Found::ImplVisit: the syn visitor for path segments.

impl<'ast> syn::visit::Visit<'ast> for Found {

	fn visit_path(&mut self, Node:&'ast syn::Path) {
		for Segment in &Node.segments {
			self.Found.insert(Segment.ident.to_string());
		}

		syn::visit::visit_path(self, Node);
	}

	fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
		self.Found.insert(Node.method.to_string());

		syn::visit::visit_expr_method_call(self, Node);
	}
}

use bbtree::unsync::BBTreeSet;

use super::Struct::Struct as Found;

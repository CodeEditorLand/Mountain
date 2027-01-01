//! # Protocol::Source::Literal::Collector::ImplVisit: the syn visitor for literal tokens.

impl<'ast> syn::visit::Visit<'ast> for Collector {
	fn visit_item_fn(&mut self, Node: &'ast syn::ItemFn) {
		let Previous =
			std::mem::replace(&mut self.Owner, Node.sig.ident.to_string());

		syn::visit::visit_item_fn(self, Node);

		self.Owner = Previous;
	}

	fn visit_impl_item_fn(&mut self, Node: &'ast syn::ImplItemFn) {
		let Previous =
			std::mem::replace(&mut self.Owner, Node.sig.ident.to_string());

		syn::visit::visit_impl_item_fn(self, Node);

		self.Owner = Previous;
	}

	fn visit_lit(&mut self, Node: &'ast syn::Lit) {
		let (Kind, Value) = match Node {
			syn::Lit::Str(Each) => ("Str", Each.value()),

			syn::Lit::Int(Each) => ("Int", Each.base10_digits().to_string()),

			syn::Lit::Float(Each) => {
				("Float", Each.base10_digits().to_string())
			},

			syn::Lit::Bool(Each) => ("Bool", Each.value.to_string()),

			syn::Lit::Char(Each) => ("Char", Each.value().to_string()),

			syn::Lit::ByteStr(Each) => {
				("Byte", String::from_utf8_lossy(&Each.value()).to_string())
			},

			syn::Lit::Byte(Each) => ("Byte", Each.value().to_string()),

			_ => return,
		};

		self.Out.push(SourceLiteral {
			Kind: Kind.to_string(),

			Line: Node.span().start().line,

			Owner: self.Owner.clone(),

			Source: self.Source.clone(),

			Value,
		});
	}
}

use super::{
	super::Struct::SourceLiteral,
	Struct::LiteralCollectorRow as Collector,
};

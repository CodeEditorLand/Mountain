//! # Protocol::Source::Policy::Collector::ImplVisit: the syn visitor for policy calls.

impl<'ast> syn::visit::Visit<'ast> for Collector<'_> {
	fn visit_expr_call(&mut self, Node: &'ast syn::ExprCall) {
		// `Duration::from_millis(500)` is a path call, not a method call; the
		// first version of this reader missed every timeout because of it.
		let Name = match Node.func.as_ref() {
			syn::Expr::Path(Each) => {
				Each.path.segments.last().map(|One| One.ident.to_string())
			},

			_ => None,
		};

		match Name {
			Some(Name) => {
				match CALL.contains(&Name.as_str()) {
					true => {
						match Node.args.first().map(ToTokens::to_token_stream) {
							Some(Tokens) => {
								let Text = Tokens.to_string();

								match Text.chars().all(|Each| {
									Each.is_ascii_digit() || Each == '_'
								}) {
									true => {
										self.Out.push(SourcePolicy {
											Call: Name,

											Line: Node.span().start().line,

											Owner: self.Owner.clone(),

											Source: self.Source.to_string(),

											Value: Text,
										});
									},

									false => {},
								}
							},

							None => {},
						}
					},

					false => {},
				}
			},

			None => {},
		}

		syn::visit::visit_expr_call(self, Node);

		use syn::spanned::Spanned;
	}

	fn visit_item_fn(&mut self, Node: &'ast syn::ItemFn) {
		let Previous =
			std::mem::replace(&mut self.Owner, Node.sig.ident.to_string());

		syn::visit::visit_item_fn(self, Node);

		self.Owner = Previous;
	}

	fn visit_expr_method_call(&mut self, Node: &'ast syn::ExprMethodCall) {
		let Name = Node.method.to_string();

		match CALL.contains(&Name.as_str()) {
			true => {
				match Node.args.first().map(ToTokens::to_token_stream) {
					Some(Tokens) => {
						let Text = Tokens.to_string();

						match Text
							.chars()
							.all(|Each| Each.is_ascii_digit() || Each == '_')
						{
							true => {
								self.Out.push(SourcePolicy {
									Call: Name,

									Line: Node.span().start().line,

									Owner: self.Owner.clone(),

									Source: self.Source.to_string(),

									Value: Text,
								});
							},

							false => {},
						}
					},

					None => {},
				}
			},

			false => {},
		}

		syn::visit::visit_expr_method_call(self, Node);

		use syn::spanned::Spanned;
	}
}

use quote::ToTokens;

use super::{
	super::{Call::Const as CALL, Struct::SourcePolicy},
	Struct::PolicyCollectorRow as Collector,
};

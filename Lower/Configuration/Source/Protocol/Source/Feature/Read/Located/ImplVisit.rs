//! # Protocol::Source::Feature::Read::Located::ImplVisit: the syn visitor for feature attributes.

impl<'ast> syn::visit::Visit<'ast> for Located<'_> {
	fn visit_attribute(&mut self, Node: &'ast syn::Attribute) {
		let Text = Node.to_token_stream().to_string();

		let Marker = "feature = \"";

		let mut Rest = Text.as_str();

		while let Some(At) = Rest.find(Marker) {
			let Tail = &Rest[At + Marker.len()..];

			let End = M!(Take_Some_Or(Tail.find('"'), Each, break));

			let Name = Tail[..End].to_string();

			match self.Declared.contains(&Name) {
				true => {},

				false => {
					self.Out.push(FeatureContract {
						Line: Node.span().start().line,

						Name,

						Source: self.Source.to_string(),
					});
				},
			}

			Rest = &Tail[End..];
		}

		syn::visit::visit_attribute(self, Node);

		use syn::spanned::Spanned;
	}
}

use quote::ToTokens;

use crate::Protocol::Source::Feature::Contract::Struct::FeatureContract;
use super::Struct::ReadLocated as Located;

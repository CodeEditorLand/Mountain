//! # Protocol::Source::Feature::Read::Collector::ImplVisit: the syn visitor for feature attributes.

impl<'ast> syn::visit::Visit<'ast> for Collector<'_> {

	fn visit_attribute(&mut self, Node:&'ast syn::Attribute) {
		let Text = Node.to_token_stream().to_string();

		let Marker = "feature = \"";

		let mut Rest = Text.as_str();

		while let Some(At) = Rest.find(Marker) {
			let Tail = &Rest[At + Marker.len()..];

			match Tail.find('"') {
				Some(End) => {
					self.Names.insert(Tail[..End].to_string());

					Rest = &Tail[End..];
				},

				None => break,
			}
		}

		syn::visit::visit_attribute(self, Node);
	}
}

use quote::ToTokens;

use super::Struct::ReadCollector as Collector;

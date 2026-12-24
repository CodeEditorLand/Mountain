//! # Protocol::Wire::Dispatch::Collector::ImplVisit: the syn visitor for dispatch matches.

use bbtree::unsync::BBTreeSet;
use super::Struct::Struct;
use super::super::Read::ChannelNames::Fn as ChannelNames;
use super::super::Read::WalkTokens::Fn as WalkTokens;

impl<'ast, 'a> syn::visit::Visit<'ast> for Struct<'a> {
	fn visit_expr_match(&mut self, Node:&'ast syn::ExprMatch) {
		let mut Names:BBTreeSet<String> = BBTreeSet::new();

		for Arm in &Node.arms {
			ChannelNames(&Arm.pat, &mut Names, self.Vocabulary);
		}

		self.Record(Names);

		syn::visit::visit_expr_match(self, Node);
	}

	fn visit_macro(&mut self, Node:&'ast syn::Macro) {
		let Segments = &Node.path.segments;

		if Segments
			.last()
			.map(|Each| Each.ident == "Trigger" || Each.ident == "Lookup")
			.unwrap_or(false)
			&& Segments
				.first()
				.map(|Each| Each.ident == "Compositional")
				.unwrap_or(false)
		{
			WalkTokens(&Node.tokens, self);
		}

		syn::visit::visit_macro(self, Node);
	}
}

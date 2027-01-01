//! # Protocol::Wire::Dispatch::Read::WalkTokens: descend macro token groups.

/// Descend macro token groups: parse a group as match arms and record its
/// top-level patterns, or recurse into nested groups.
pub(crate) fn Fn(
	Tokens: &proc_macro2::TokenStream,

	Collector: &mut Collector<'_>,
) {
	for Tree in Tokens.clone() {
		let Group = match Tree {
			proc_macro2::TokenTree::Group(Value) => Value,

			_ => continue,
		};

		let Stream = Group.stream();

		let Expression = match syn::parse2::<syn::Expr>(
			quote::quote! { match __Land { #Stream } },
		) {
			Ok(Expression) => Expression,

			Err(_) => {
				Fn(&Stream, Collector);

				continue;
			},
		};

		let syn::Expr::Match(Match) = &Expression else {
			Fn(&Stream, Collector);

			continue;
		};

		let mut Names: BBTreeSet<String> = BBTreeSet::new();

		for Arm in &Match.arms {
			ChannelNames(&Arm.pat, &mut Names, Collector.Vocabulary);
		}

		Collector.Record(Names);

		// Visit arm bodies so nested matches and macros keep the same
		// coverage as a real match in the syntax tree.
		syn::visit::visit_expr(Collector, &Expression);

		continue;
	}
}

use bbtree::unsync::BBTreeSet;

use super::{
	super::Collector::Struct::DispatchCollectorRow as Collector,
	ChannelNames::Fn as ChannelNames,
};

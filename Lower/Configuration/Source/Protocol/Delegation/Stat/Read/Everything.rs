//! # Protocol::Delegation::Stat::Read::Everything: every path segment named in one file.

/// Every path segment named in one file.
pub(crate) fn Fn(Source: &syn::File) -> BBTreeSet<String> {
	let mut Visitor = Found { Found: BBTreeSet::new() };

	syn::visit::Visit::visit_file(&mut Visitor, Source);

	Visitor.Found
}

use bbtree::unsync::BBTreeSet;

use super::super::Found::Struct::StatFound as Found;

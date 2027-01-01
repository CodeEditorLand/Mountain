//! # Protocol::Delegation::Stat::Read::Names: every path segment named in one block.

/// Every path segment named in one block.
pub(crate) fn Fn(Block: &syn::Block) -> BBTreeSet<String> {
	let mut Visitor = Found { Found: BBTreeSet::new() };

	syn::visit::Visit::visit_block(&mut Visitor, Block);

	Visitor.Found
}

use bbtree::unsync::BBTreeSet;

use super::super::Found::Struct::StatFound as Found;

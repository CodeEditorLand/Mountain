//! # LibraryMountain::Wiring::Node::Family: RPC family resolver node

/// The RPC family resolver node.
pub fn Fn() -> Node::Struct {
	Node::From_Kind::Fn(
		"operation",
		&(crate::Wiring::Constants::Graph::Family::Const.to_string()),
	)
	.expect("operation node")
}

use Compositional::Graph::Vocabulary::Node;

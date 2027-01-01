//! # LibraryMountain::Wiring::Node::Dispatcher: RPC method dispatcher node

/// The RPC method dispatcher node.
pub fn Fn() -> Node::Struct {
	Node::From_Kind::Fn(
		"operation",
		&(crate::Wiring::Constants::Graph::Dispatch::Const.to_string(),),
	)
	.expect("operation node")
}

use Compositional::Graph::Vocabulary::Node;

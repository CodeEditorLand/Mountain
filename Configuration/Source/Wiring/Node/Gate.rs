//! # LibraryMountain::Wiring::Node::Gate: feature gate node

/// The `Surface_Generated` feature gate node.
pub fn Fn() -> Node::Struct {
	Node::From_Kind::Fn(
		"guard",
		&(crate::Wiring::Constants::Graph::Gate::Const.to_string()),
	)
	.expect("guard node")
}

use Compositional::Graph::Vocabulary::Node;

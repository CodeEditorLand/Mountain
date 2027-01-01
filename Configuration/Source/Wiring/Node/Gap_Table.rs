//! # LibraryMountain::Wiring::Node::Gap_Table: generated gap table node

/// The generated gap table node.
pub fn Fn() -> Node::Struct {
	Node::From_Kind::Fn(
		"binding",
		&(crate::Wiring::Constants::Graph::Gaps::Const.to_string()),
	)
	.expect("binding node")
}

use Compositional::Graph::Vocabulary::Node;

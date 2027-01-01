//! # LibraryMountain::Wiring::Node::Handler_Table: generated handler table node

/// The generated handler table node.
pub fn Fn() -> Node::Struct {
	Node::From_Kind::Fn(
		"binding",
		&(crate::Wiring::Constants::Graph::Handlers::Const.to_string()),
	)
	.expect("binding node")
}

use Compositional::Graph::Vocabulary::Node;

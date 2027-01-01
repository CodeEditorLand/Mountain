//! # LibraryMountain::Wiring::Node::Method_Table: generated method table node

/// The generated method table node.
pub fn Fn() -> Node::Struct {
	Node::From_Kind::Fn(
		"binding",
		&(crate::Wiring::Constants::Graph::Methods::Const.to_string()),
	)
	.expect("binding node")
}

use Compositional::Graph::Vocabulary::Node;

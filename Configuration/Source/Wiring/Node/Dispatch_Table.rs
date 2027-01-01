//! # LibraryMountain::Wiring::Node::Dispatch_Table: generated dispatch table node

/// The generated dispatch table node.
pub fn Fn() -> Node::Struct {
	Node::From_Kind::Fn(
		"binding",
		&(crate::Wiring::Constants::Graph::Dispatch_Table::Const.to_string(),),
	)
	.expect("binding node")
}

use Compositional::Graph::Vocabulary::Node;

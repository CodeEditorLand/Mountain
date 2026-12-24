//! # LibraryMountain::Wiring::Node::Dispatch_Table: generated dispatch table node

use Compositional::Graph::Vocabulary::Node::Enum as Node;

/// The generated dispatch table node.
pub fn Fn() -> Node {
	Node::Binding(
		crate::Wiring::Constants::Graph::Dispatch_Table::Const.to_string(),
	)
}

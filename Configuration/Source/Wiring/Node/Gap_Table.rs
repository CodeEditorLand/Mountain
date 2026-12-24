//! # LibraryMountain::Wiring::Node::Gap_Table: generated gap table node

use Compositional::Graph::Node;

/// The generated gap table node.
pub fn Fn() -> Node {
	Node::Binding(crate::Wiring::Constants::Graph::Gaps::Const.to_string())
}

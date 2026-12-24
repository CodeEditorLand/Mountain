//! # LibraryMountain::Wiring::Node::Handler_Table: generated handler table node

use Compositional::Graph::Vocabulary::Node::Enum as Node;

/// The generated handler table node.
pub fn Fn() -> Node {
	Node::Binding(crate::Wiring::Constants::Graph::Handlers::Const.to_string())
}

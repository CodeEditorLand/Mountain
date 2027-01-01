//! # LibraryMountain::Test::Wiring::Graph::Graph_Folds_And_Is_Acyclic: Graph_Folds_And_Is_Acyclic

/// The graph folds, validates and has the declared shape.
#[test]
fn Fn() {
	let Graph = Wiring::Topology::Graph::Fn()
		.expect("the wiring graph folds and validates");

	assert!(
		Connective::Validate::Fn(&Graph).is_ok(),
		"graph endpoints validate"
	);

	assert!(
		Connective::Check_Digest::Fn(&Graph),
		"graph digest matches its text"
	);

	assert_eq!(Graph.Body.Nodes.len(), 9, "declared node count");

	assert_eq!(Graph.Body.Connections.len(), 15, "declared edge count");

	let Roots = Connective::Roots::Fn(&Graph);

	assert_eq!(Roots.len(), 1, "one root");

	assert_eq!(
		Roots[0],
		&Wiring::Node::Gate::Fn(),
		"the Surface_Generated guard is the only root"
	);

	let Leaves = Connective::Leaves::Fn(&Graph);

	assert_eq!(Leaves.len(), 5, "five leaves");

	for Table in [
		Wiring::Node::Gap_Table::Fn(),
		Wiring::Node::Handler_Table::Fn(),
		Wiring::Node::Method_Table::Fn(),
		Wiring::Node::Dispatch_Table::Fn(),
		Wiring::Node::Contract::Fn(),
	] {
		assert!(
			Leaves.iter().any(|Each| *Each == &Table),
			"`{}` is a leaf",
			Node::Key::Fn(&Table)
		);
	}
}

use Compositional::Graph::{
	Structure::{Connection, Connective},
	Vocabulary::{Edge::VocabularyEdge as Edge, Node},
};
use Composite::Structure::Atlas::Atlas::AtlasAtlas as Atlas;
use LibraryMountain::{
	AtlasNodes,
	ExtHostRPC::MainThreadCommandsShape::executeCommand,
	Generated,
	Wiring,
};

use crate::Support::{
	Assert_Edge::Fn as Assert_Edge,
	Attribute::Fn as Attribute,
};

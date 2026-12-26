//! # LibraryMountain::Test::Wiring::Graph::Graph_Folds_And_Is_Acyclic: Graph_Folds_And_Is_Acyclic

/// The graph folds, validates and has the declared shape.
#[test]
fn Fn() {

	let Graph = Wiring::Topology::Graph::Fn()
		.expect("the wiring graph folds and validates");

	assert!(Graph.Validate().is_ok(), "graph endpoints validate");

	assert!(Graph.Check_Digest(), "graph digest matches its text");

	assert_eq!(Graph.Nodes.len(), 9, "declared node count");

	assert_eq!(Graph.Connections.len(), 15, "declared edge count");

	let Roots = Graph.Roots();

	assert_eq!(Roots.len(), 1, "one root");

	assert_eq!(
		Roots[0],

		&Wiring::Node::Gate::Fn(),

		"the Water_Generated guard is the only root"
	);

	let Leaves = Graph.Leaves();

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

			Table.Key()
		);
	}
}

use Compositional::Graph::{
	Structure::{
		Connection::Struct as Connection,
		Connective::Struct as Connective,
	},
	Vocabulary::{Edge::Enum as Edge, Node::Enum as Node},
};

use Composite::Structure::Atlas::Atlas::Struct as Atlas;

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

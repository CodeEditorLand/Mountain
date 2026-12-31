//! # LibraryMountain::Test::Wiring::Graph::Impact_Query_Reports_Dependents: Impact_Query_Reports_Dependents

/// Impact returns the node and its transitive dependents.
#[test]
fn Fn() {
	let Graph = Wiring::Topology::Graph::Fn()
		.expect("the wiring graph folds and validates");

	assert_eq!(
		Wiring::Topology::Impact::Fn(&Graph, &Wiring::Node::Gate::Fn()).len(),
		Graph.Nodes.len(),
		"the guard impacts every node"
	);

	let Table_Impact = Wiring::Topology::Impact::Fn(
		&Graph,
		&Wiring::Node::Dispatch_Table::Fn(),
	);

	for Expected in [
		Wiring::Node::Dispatch_Table::Fn(),
		Wiring::Node::Dispatcher::Fn(),
		Wiring::Node::Family::Fn(),
		Wiring::Node::Tile::Fn(),
	] {
		assert!(
			Table_Impact.contains(&Expected),
			"`{}` depends on the dispatch table",
			Expected.Key()
		);
	}

	assert!(
		!Table_Impact.contains(&Wiring::Node::Contract::Fn()),
		"the contract does not depend on the dispatch table"
	);

	assert!(
		!Table_Impact.contains(&Wiring::Node::Gate::Fn()),
		"the guard does not depend on the dispatch table"
	);

	let Tile_Impact =
		Wiring::Topology::Impact::Fn(&Graph, &Wiring::Node::Tile::Fn());

	assert_eq!(Tile_Impact.len(), 1, "only the tile impacts the tile");

	assert!(Tile_Impact.contains(&Wiring::Node::Tile::Fn()));

	let Sorted = {
		let mut Keys:Vec<String> = Tile_Impact.iter().map(Node::Key).collect();

		Keys.sort();

		Keys
	};

	assert_eq!(
		Tile_Impact.iter().map(Node::Key).collect::<Vec<String>>(),
		Sorted,
		"impact is sorted by canonical key"
	);

	assert!(
		Wiring::Topology::Impact::Fn(
			&Graph,
			&Node::Operation("Mountain.RPC.Missing".to_string())
		)
		.is_empty(),
		"an absent node has no impact"
	);
}

use Compositional::Graph::{
	Structure::{
		Connection::StructureConnection as Connection,
		Connective::StructureConnective as Connective,
	},
	Vocabulary::{Edge::VocabularyEdge as Edge, Node::VocabularyNode as Node},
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

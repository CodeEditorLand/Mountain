//! # LibraryMountain::Test::Wiring::Graph::Graph_Declares_Expected_Nodes_And_Edges: Graph_Declares_Expected_Nodes_And_Edges

/// The expected nodes and typed edges are declared.
#[test]
fn Fn() {
	let Graph = Wiring::Topology::Graph::Fn()
		.expect("the wiring graph folds and validates");

	for Expected in [
		Node::Invocation(Wiring::Constants::Tile::Tile::Const.to_string()),
		Node::Operation(Wiring::Constants::Graph::Family::Const.to_string()),
		Node::Operation(Wiring::Constants::Graph::Dispatch::Const.to_string()),
		Node::Binding(Wiring::Constants::Graph::Gaps::Const.to_string()),
		Node::Binding(Wiring::Constants::Graph::Handlers::Const.to_string()),
		Node::Binding(Wiring::Constants::Graph::Methods::Const.to_string()),
		Node::Binding(
			Wiring::Constants::Graph::Dispatch_Table::Const.to_string(),
		),
		Node::Capability(Wiring::Constants::Graph::Contract::Const.to_string()),
		Node::Guard(Wiring::Constants::Graph::Gate::Const.to_string()),
	] {
		assert!(Graph.Has(&Expected), "node `{}` is present", Expected.Key());
	}

	Assert_Edge(
		&Graph,
		Wiring::Node::Tile::Fn(),
		Edge::Uses,
		Wiring::Node::Family::Fn(),
	);

	Assert_Edge(
		&Graph,
		Wiring::Node::Family::Fn(),
		Edge::Uses,
		Wiring::Node::Dispatcher::Fn(),
	);

	for Table in [
		Wiring::Node::Gap_Table::Fn(),
		Wiring::Node::Handler_Table::Fn(),
		Wiring::Node::Method_Table::Fn(),
		Wiring::Node::Dispatch_Table::Fn(),
	] {
		Assert_Edge(
			&Graph,
			Wiring::Node::Dispatcher::Fn(),
			Edge::Requires,
			Table.clone(),
		);

		Assert_Edge(&Graph, Wiring::Node::Gate::Fn(), Edge::Guards, Table);
	}

	Assert_Edge(
		&Graph,
		Wiring::Node::Tile::Fn(),
		Edge::Binds,
		Wiring::Node::Contract::Fn(),
	);

	for Guarded in [
		Wiring::Node::Tile::Fn(),
		Wiring::Node::Family::Fn(),
		Wiring::Node::Dispatcher::Fn(),
		Wiring::Node::Contract::Fn(),
	] {
		Assert_Edge(&Graph, Wiring::Node::Gate::Fn(), Edge::Guards, Guarded);
	}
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

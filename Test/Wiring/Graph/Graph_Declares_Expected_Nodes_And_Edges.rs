//! # LibraryMountain::Test::Wiring::Graph::Graph_Declares_Expected_Nodes_And_Edges: Graph_Declares_Expected_Nodes_And_Edges

/// The expected nodes and typed edges are declared.
#[test]
fn Fn() {
	let Graph = Wiring::Topology::Graph::Fn()
		.expect("the wiring graph folds and validates");

	for Expected in [
		Node::From_Kind::Fn(
			"invocation",
			&(Wiring::Constants::Tile::Tile::Const.to_string()),
		)
		.expect("invocation node"),
		Node::From_Kind::Fn(
			"operation",
			&(Wiring::Constants::Graph::Family::Const.to_string()),
		)
		.expect("operation node"),
		Node::From_Kind::Fn(
			"operation",
			&(Wiring::Constants::Graph::Dispatch::Const.to_string()),
		)
		.expect("operation node"),
		Node::From_Kind::Fn(
			"binding",
			&(Wiring::Constants::Graph::Gaps::Const.to_string()),
		)
		.expect("binding node"),
		Node::From_Kind::Fn(
			"binding",
			&(Wiring::Constants::Graph::Handlers::Const.to_string()),
		)
		.expect("binding node"),
		Node::From_Kind::Fn(
			"binding",
			&(Wiring::Constants::Graph::Methods::Const.to_string()),
		)
		.expect("binding node"),
		Node::From_Kind::Fn(
			"binding",
			&(Wiring::Constants::Graph::Dispatch_Table::Const.to_string()),
		)
		.expect("binding node"),
		Node::From_Kind::Fn(
			"capability",
			&(Wiring::Constants::Graph::Contract::Const.to_string()),
		)
		.expect("capability node"),
		Node::From_Kind::Fn(
			"guard",
			&(Wiring::Constants::Graph::Gate::Const.to_string()),
		)
		.expect("guard node"),
	] {
		assert!(
			Connective::Has::Fn(&Graph, &Expected),
			"node `{}` is present",
			Node::Key::Fn(&Expected)
		);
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

//! # LibraryMountain::Test::Wiring::Support::Assert_Edge: shared test helper

/// Asserts a connection is present in the graph.
pub fn Fn(Graph:&Connective, From:Node, Kind:Edge, To:Node) {

	let Expected = Connection::New(From.clone(), Kind, To.clone());

	assert!(
		Graph.Connections.contains(&Expected),

		"missing edge {}",

		Expected.Key()
	);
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

use crate::Support::Attribute::Fn as Attribute;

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

use crate::Support::Attribute::Fn as Attribute;

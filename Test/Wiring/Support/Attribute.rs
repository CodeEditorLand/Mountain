//! # LibraryMountain::Test::Wiring::Support::Attribute: shared test helper

/// One Atlas node attribute value by key.
pub fn Fn(Node:&Composite::Structure::Atlas::Node::Struct, Key:&str) -> String {
	Node.Body.Attributes
		.iter()
		.find(|(Each, _)| Each == Key)
		.map(|(_, Value)| Value.clone())
		.unwrap_or_default()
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

use crate::Support::Assert_Edge::Fn as Assert_Edge;

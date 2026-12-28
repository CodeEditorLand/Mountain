//! # LibraryMountain::Test::Wiring::Support::Attribute: shared test helper

/// One Atlas node attribute value by key.
pub fn Fn(Node:&Composite::Structure::Atlas::Node::Struct, Key:&str) -> String {

	Node.Attributes
		.iter()
		.find(|(Each, _)| Each == Key)
		.map(|(_, Value)| Value.clone())
		.unwrap_or_default()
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

use crate::Support::Assert_Edge::Fn as Assert_Edge;

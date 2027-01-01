//! # LibraryMountain::Test::Wiring::Support::Assert_Edge: shared test helper

/// Asserts a connection is present in the graph.
pub fn Fn(Graph: &Connective, From: Node, Kind: Edge, To: Node) {
	let Expected = Connection::New::Fn(From.clone(), Kind, To.clone());

	assert!(
		Graph.Body.Connections.contains(&Expected),
		"missing edge {}",
		Connection::Key::Fn(&Expected)
	);
}

use Compositional::Graph::{
	Structure::{Connection, Connective::Struct as Connective},
	Vocabulary::{Edge::VocabularyEdge as Edge, Node::Struct as Node},
};

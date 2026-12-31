//! # LibraryMountain::Test::Wiring::Graph::Graph_Is_Deterministic: Graph_Is_Deterministic

/// Folding is deterministic, order-independent and parse-round-trippable.
#[test]
fn Fn() {
	let First = Wiring::Topology::Graph::Fn()
		.expect("the wiring graph folds and validates");

	let Second = Wiring::Topology::Graph::Fn()
		.expect("the wiring graph folds and validates");

	assert_eq!(First.Nodes, Second.Nodes, "nodes are deterministic");

	assert_eq!(
		First.Connections, Second.Connections,
		"connections are deterministic"
	);

	assert_eq!(First.Digest, Second.Digest, "digest is deterministic");

	let mut Nodes = Wiring::Topology::Nodes::Fn();

	Nodes.reverse();

	let mut Connections = Wiring::Topology::Connections::Fn();

	Connections.reverse();

	assert_eq!(
		Connective::Fold(Nodes, Connections)
			.expect("reversed inputs fold and validate")
			.Digest,
		First.Digest,
		"input order does not change the digest"
	);

	let Parsed =
		Connective::Parse(&First.Text()).expect("canonical text parses back");

	assert_eq!(Parsed.Digest, First.Digest, "parse round-trip digest");

	assert_eq!(Parsed.Nodes, First.Nodes, "parse round-trip nodes");

	assert_eq!(
		Parsed.Connections, First.Connections,
		"parse round-trip connections"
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

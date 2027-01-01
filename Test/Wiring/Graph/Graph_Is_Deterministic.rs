//! # LibraryMountain::Test::Wiring::Graph::Graph_Is_Deterministic: Graph_Is_Deterministic

/// Folding is deterministic, order-independent and parse-round-trippable.
#[test]
fn Fn() {
	let First = Wiring::Topology::Graph::Fn()
		.expect("the wiring graph folds and validates");

	let Second = Wiring::Topology::Graph::Fn()
		.expect("the wiring graph folds and validates");

	assert_eq!(First.Body.Nodes, Second.Body.Nodes, "nodes are deterministic");

	assert_eq!(
		First.Body.Connections, Second.Body.Connections,
		"connections are deterministic"
	);

	assert_eq!(
		First.Body.Digest, Second.Body.Digest,
		"digest is deterministic"
	);

	let mut Nodes = Wiring::Topology::Nodes::Fn();

	Nodes.reverse();

	let mut Connections = Wiring::Topology::Connections::Fn();

	Connections.reverse();

	assert_eq!(
		Connective::Fold::Fn(Nodes, Connections)
			.expect("reversed inputs fold and validate")
			.Body
			.Digest,
		First.Body.Digest,
		"input order does not change the digest"
	);

	let Parsed = Connective::Parse::Fn(&Connective::Text::Fn(&First))
		.expect("canonical text parses back");

	assert_eq!(
		Parsed.Body.Digest, First.Body.Digest,
		"parse round-trip digest"
	);

	assert_eq!(Parsed.Body.Nodes, First.Body.Nodes, "parse round-trip nodes");

	assert_eq!(
		Parsed.Body.Connections, First.Body.Connections,
		"parse round-trip connections"
	);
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

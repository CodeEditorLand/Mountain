//! # LibraryMountain::Test::Wiring::Graph::Graph_Is_Deterministic: Graph_Is_Deterministic

use Compositional::Graph::{
	Structure::{Connection::Struct as Connection, Connective::Struct as Connective},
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
use crate::Support::Attribute::Fn as Attribute;

/// Folding is deterministic, order-independent and parse-round-trippable.
#[test]
fn Fn() {
	let First = Wiring::Topology::Graph::Fn().expect("the wiring graph folds and validates");

	let Second = Wiring::Topology::Graph::Fn().expect("the wiring graph folds and validates");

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

	let Reversed = Connective::Fold(Nodes, Connections)
		.expect("reversed inputs fold and validate");

	assert_eq!(
		Reversed.Digest, First.Digest,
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

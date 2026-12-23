//! # LibraryMountain::Test::Wiring: `$executeCommand` wiring graph test
//!
//! ## Contract
//!
//! - `Graph_Folds_And_Is_Acyclic`: asserts `Wiring::Graph` folds, validates,
//!   carries a matching digest, declares the 9 expected nodes and 15 expected
//!   edges, has the `Water_Generated` guard as its only root and the four
//!   generated tables plus the contract as its leaves.
//! - `Graph_Declares_Expected_Nodes_And_Edges`: asserts the tile, RPC
//!   family/dispatch, generated RPC table, generated surface contract and
//!   `Water_Generated` nodes and the `Uses`/`Requires`/`Binds`/`Guards` edges
//!   between them.
//! - `Graph_Is_Deterministic`: asserts two folds have the same nodes, edges and
//!   digest, that folding reversed inputs gives the same digest, and that
//!   canonical text round-trips through `Connective::Parse`.
//! - `Impact_Query_Reports_Dependents`: asserts `Wiring::Impact` returns the
//!   node and its transitive dependents, sorted, with the guard impacting every
//!   node and an absent node impacting nothing.
//! - `Generated_Tables_Ground_The_Declaration`: asserts the generated
//!   `Generated::RPC` handler, method and dispatch rows for
//!   `MainThreadCommandsShape/$executeCommand` exist and that the wiring
//!   constants match the tile constants.
//! - `MUST` fail when the graph gains a cycle, loses a node or edge, folds
//!   non-deterministically, or disagrees with the generated rows (mechanism:
//!   `assert!`/`assert_eq!`).
//!
//! ## Limits
//!
//! - Checks the declaration only; it does not execute the RPC chain.
//! - Requires `Water_Generated`, the gate of the chain it declares.

#![cfg(feature = "Water_Generated")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use Compositional::Graph::{Connection, Connective, Edge, Node};
use Composite::Atlas::Atlas;
use LibraryMountain::{
	AtlasNodes,
	ExtHostRPC::MainThreadCommandsShape::executeCommand,
	Generated,
	Wiring,
};

/// Asserts a connection is present in the graph.
fn Assert_Edge(Graph:&Connective, From:Node, Kind:Edge, To:Node) {
	let Expected = Connection::New(From.clone(), Kind, To.clone());

	assert!(
		Graph.Connections.contains(&Expected),
		"missing edge {}",
		Expected.Key()
	);
}

/// The graph folds, validates and has the declared shape.
#[test]
fn Graph_Folds_And_Is_Acyclic() {
	let Graph = Wiring::Graph().expect("the wiring graph folds and validates");

	assert!(Graph.Validate().is_ok(), "graph endpoints validate");

	assert!(Graph.Check_Digest(), "graph digest matches its text");

	assert_eq!(Graph.Nodes.len(), 9, "declared node count");

	assert_eq!(Graph.Connections.len(), 15, "declared edge count");

	let Roots = Graph.Roots();

	assert_eq!(Roots.len(), 1, "one root");

	assert_eq!(
		Roots[0],
		&Wiring::Gate(),
		"the Water_Generated guard is the only root"
	);

	let Leaves = Graph.Leaves();

	assert_eq!(Leaves.len(), 5, "five leaves");

	for Table in [
		Wiring::Gap_Table(),
		Wiring::Handler_Table(),
		Wiring::Method_Table(),
		Wiring::Dispatch_Table(),
		Wiring::Contract(),
	] {
		assert!(
			Leaves.iter().any(|Each| *Each == &Table),
			"`{}` is a leaf",
			Table.Key()
		);
	}
}

/// The expected nodes and typed edges are declared.
#[test]
fn Graph_Declares_Expected_Nodes_And_Edges() {
	let Graph = Wiring::Graph().expect("the wiring graph folds and validates");

	for Expected in [
		Node::Invocation(Wiring::TILE.to_string()),
		Node::Operation(Wiring::FAMILY.to_string()),
		Node::Operation(Wiring::DISPATCH.to_string()),
		Node::Binding(Wiring::GAPS.to_string()),
		Node::Binding(Wiring::HANDLERS.to_string()),
		Node::Binding(Wiring::METHODS.to_string()),
		Node::Binding(Wiring::DISPATCH_TABLE.to_string()),
		Node::Capability(Wiring::CONTRACT.to_string()),
		Node::Guard(Wiring::GATE.to_string()),
	] {
		assert!(Graph.Has(&Expected), "node `{}` is present", Expected.Key());
	}

	Assert_Edge(&Graph, Wiring::Tile(), Edge::Uses, Wiring::Family());

	Assert_Edge(&Graph, Wiring::Family(), Edge::Uses, Wiring::Dispatcher());

	for Table in [
		Wiring::Gap_Table(),
		Wiring::Handler_Table(),
		Wiring::Method_Table(),
		Wiring::Dispatch_Table(),
	] {
		Assert_Edge(
			&Graph,
			Wiring::Dispatcher(),
			Edge::Requires,
			Table.clone(),
		);

		Assert_Edge(&Graph, Wiring::Gate(), Edge::Guards, Table);
	}

	Assert_Edge(&Graph, Wiring::Tile(), Edge::Binds, Wiring::Contract());

	for Guarded in [
		Wiring::Tile(),
		Wiring::Family(),
		Wiring::Dispatcher(),
		Wiring::Contract(),
	] {
		Assert_Edge(&Graph, Wiring::Gate(), Edge::Guards, Guarded);
	}
}

/// Folding is deterministic, order-independent and parse-round-trippable.
#[test]
fn Graph_Is_Deterministic() {
	let First = Wiring::Graph().expect("the wiring graph folds and validates");

	let Second = Wiring::Graph().expect("the wiring graph folds and validates");

	assert_eq!(First.Nodes, Second.Nodes, "nodes are deterministic");

	assert_eq!(
		First.Connections, Second.Connections,
		"connections are deterministic"
	);

	assert_eq!(First.Digest, Second.Digest, "digest is deterministic");

	let mut Nodes = Wiring::Nodes();

	Nodes.reverse();

	let mut Connections = Wiring::Connections();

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

/// Impact returns the node and its transitive dependents.
#[test]
fn Impact_Query_Reports_Dependents() {
	let Graph = Wiring::Graph().expect("the wiring graph folds and validates");

	let Gate_Impact = Wiring::Impact(&Graph, &Wiring::Gate());

	assert_eq!(
		Gate_Impact.len(),
		Graph.Nodes.len(),
		"the guard impacts every node"
	);

	let Table_Impact = Wiring::Impact(&Graph, &Wiring::Dispatch_Table());

	for Expected in [
		Wiring::Dispatch_Table(),
		Wiring::Dispatcher(),
		Wiring::Family(),
		Wiring::Tile(),
	] {
		assert!(
			Table_Impact.contains(&Expected),
			"`{}` depends on the dispatch table",
			Expected.Key()
		);
	}

	assert!(
		!Table_Impact.contains(&Wiring::Contract()),
		"the contract does not depend on the dispatch table"
	);

	assert!(
		!Table_Impact.contains(&Wiring::Gate()),
		"the guard does not depend on the dispatch table"
	);

	let Tile_Impact = Wiring::Impact(&Graph, &Wiring::Tile());

	assert_eq!(Tile_Impact.len(), 1, "only the tile impacts the tile");

	assert!(Tile_Impact.contains(&Wiring::Tile()));

	let Sorted = {
		let mut Keys:Vec<String> = Tile_Impact.iter().map(Node::Key).collect();

		Keys.sort();

		Keys
	};

	assert_eq!(
		Tile_Impact.iter().map(Node::Key).collect::<Vec<String>>(),
		Sorted,
		"impact is sorted by canonical key"
	);

	let Unknown = Node::Operation("Mountain.RPC.Missing".to_string());

	assert!(
		Wiring::Impact(&Graph, &Unknown).is_empty(),
		"an absent node has no impact"
	);
}

/// The declaration is grounded in the generated RPC rows and the tile.
#[test]
fn Generated_Tables_Ground_The_Declaration() {
	assert_eq!(Wiring::TILE, executeCommand::TILE, "tile id");

	assert_eq!(Wiring::SURFACE, executeCommand::SURFACE, "surface");

	assert_eq!(Wiring::SHAPE, executeCommand::SHAPE, "shape");

	assert_eq!(Wiring::METHOD, executeCommand::METHOD, "method");

	let Handler = Generated::RPC::Find("ExtHostRPC/MainThreadCommandsShape")
		.expect("generated handler row for MainThreadCommandsShape");

	assert_eq!(Handler.Shape, Wiring::SHAPE, "handler shape");

	assert_eq!(
		Handler.Surface, "ExtHostRPC/MainThreadCommandsShape",
		"handler surface"
	);

	assert_eq!(
		Handler.Tile, "Mountain/ExtHostRPC/MainThreadCommandsShape",
		"handler tile"
	);

	assert!(
		Generated::RPC::Find_Method(Wiring::SURFACE).is_some(),
		"generated method row for the tile surface"
	);

	assert!(
		Generated::RPC::Find_Dispatch(Wiring::SURFACE).is_some(),
		"generated dispatch row for the tile surface"
	);

	let Dispatch =
		Generated::RPC::Dispatch_Method(Wiring::SHAPE, Wiring::METHOD)
			.expect("generated dispatch row for the shape/method pair");

	assert_eq!(Dispatch.Surface, Wiring::SURFACE, "dispatch surface");

	assert!(
		Generated::RPC::Find_Gap(Wiring::SURFACE).is_none(),
		"the tile surface is not an explicit gap"
	);

	assert!(
		Generated::RPC::HANDLERS.iter().any(|Row| Row.Shape == Wiring::SHAPE),
		"handler table carries the shape"
	);

	assert!(
		Generated::RPC::DISPATCH
			.iter()
			.any(|Row| Row.Surface == Wiring::SURFACE),
		"dispatch table carries the tile surface"
	);
}

/// One Atlas node attribute value by key.
fn Attribute(Node:&Composite::Atlas::Node, Key:&str) -> String {
	Node.Attributes
		.iter()
		.find(|(Each, _)| Each == Key)
		.map(|(_, Value)| Value.clone())
		.unwrap_or_default()
}

#[test]
fn Atlas_Nodes_Match_The_Wiring_Graph() {
	let Nodes =
		Atlas::Parse_Nodes(AtlasNodes::NODES, None).expect("Atlas nodes");

	let Manifest_Nodes:std::collections::BTreeSet<String> = Nodes
		.iter()
		.filter(|Each| Each.Kind != "GraphEdge" && Each.ID != "Mountain.Wiring")
		.map(|Each| {
			format!(
				"{}:{}",
				Attribute(Each, "GraphKind"),
				Attribute(Each, "Name")
			)
		})
		.collect();

	let Wiring_Nodes:std::collections::BTreeSet<String> =
		Wiring::Nodes().iter().map(Node::Key).collect();

	assert_eq!(Manifest_Nodes, Wiring_Nodes, "Atlas nodes match Wiring::Nodes");

	let Manifest_Edges =
		Nodes.iter().filter(|Each| Each.Kind == "GraphEdge").count();

	assert_eq!(
		Manifest_Edges,
		Wiring::Connections().len(),
		"Atlas edges match Wiring::Connections"
	);

	let Root = Nodes
		.iter()
		.find(|Each| Each.ID == "Mountain.Wiring")
		.expect("Atlas root");

	assert_eq!(
		Root.Parent.as_deref(),
		Some("Land/Element/Mountain/Configuration/Source/Wiring.rs")
	);
}

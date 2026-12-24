//! # LibraryMountain::Test::Wiring::Graph::Atlas_Nodes_Match_The_Wiring_Graph: Atlas_Nodes_Match_The_Wiring_Graph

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

#[test]
fn Fn() {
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
		Wiring::Topology::Nodes::Fn().iter().map(Node::Key).collect();

	assert_eq!(Manifest_Nodes, Wiring_Nodes, "Atlas nodes match Wiring::Topology::Nodes::Fn");

	let Manifest_Edges =
		Nodes.iter().filter(|Each| Each.Kind == "GraphEdge").count();

	assert_eq!(
		Manifest_Edges,
		Wiring::Topology::Connections::Fn().len(),
		"Atlas edges match Wiring::Topology::Connections::Fn"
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

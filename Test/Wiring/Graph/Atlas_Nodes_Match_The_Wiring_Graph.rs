//! # LibraryMountain::Test::Wiring::Graph::Atlas_Nodes_Match_The_Wiring_Graph: Atlas_Nodes_Match_The_Wiring_Graph

#[test]
fn Fn() {
	assert_eq!(
		AtlasNodes::NODES,
		AtlasNodes::Expected_Text(),
		"AtlasNodes::NODES is the canonical Wiring::Descriptor::Atlas_Text() projection"
	);

	let Nodes =
		Atlas::Parse_Nodes(AtlasNodes::NODES, None).expect("Atlas nodes");

	let Manifest_Nodes:BBTreeSet<String> = Nodes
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

	let Wiring_Nodes:BBTreeSet<String> =
		Wiring::Topology::Nodes::Fn().iter().map(Node::Key).collect();

	assert_eq!(
		Manifest_Nodes, Wiring_Nodes,
		"Atlas nodes match Wiring::Topology::Nodes::Fn"
	);

	assert_eq!(
		Nodes.iter().filter(|Each| Each.Kind == "GraphEdge").count(),
		Wiring::Topology::Connections::Fn().len(),
		"Atlas edges match Wiring::Topology::Connections::Fn"
	);

	assert_eq!(
		Nodes
			.iter()
			.find(|Each| Each.ID == "Mountain.Wiring")
			.expect("Atlas root")
			.Parent
			.as_deref(),
		Some("Land/Element/Mountain/Configuration/Source/Wiring.rs")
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

use bbtree::unsync::BBTreeSet;

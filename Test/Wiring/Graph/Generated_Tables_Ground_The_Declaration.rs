//! # LibraryMountain::Test::Wiring::Graph::Generated_Tables_Ground_The_Declaration: Generated_Tables_Ground_The_Declaration

/// The declaration is grounded in the generated RPC rows and the tile.
#[test]
fn Fn() {
	assert_eq!(
		Wiring::Constants::Tile::Tile::Const,
		executeCommand::Contract::TILE::Const,
		"tile id"
	);

	assert_eq!(
		Wiring::Constants::Tile::Surface::Const,
		executeCommand::Contract::SURFACE::Const,
		"surface"
	);

	assert_eq!(
		Wiring::Constants::Tile::Shape::Const,
		executeCommand::Contract::SHAPE::Const,
		"shape"
	);

	assert_eq!(
		Wiring::Constants::Tile::Method::Const,
		executeCommand::Contract::METHOD::Const,
		"method"
	);

	let Handler = Generated::RPC::Find("ExtHostRPC/MainThreadCommandsShape")
		.expect("generated handler row for MainThreadCommandsShape");

	assert_eq!(
		Handler.Shape,
		Wiring::Constants::Tile::Shape::Const,
		"handler shape"
	);

	assert_eq!(
		Handler.Surface, "ExtHostRPC/MainThreadCommandsShape",
		"handler surface"
	);

	assert_eq!(
		Handler.Tile, "Mountain/ExtHostRPC/MainThreadCommandsShape",
		"handler tile"
	);

	assert!(
		Generated::RPC::Find_Method(Wiring::Constants::Tile::Surface::Const)
			.is_some(),
		"generated method row for the tile surface"
	);

	assert!(
		Generated::RPC::Find_Dispatch(Wiring::Constants::Tile::Surface::Const)
			.is_some(),
		"generated dispatch row for the tile surface"
	);

	assert_eq!(
		Generated::RPC::Dispatch_Method(
			Wiring::Constants::Tile::Shape::Const,
			Wiring::Constants::Tile::Method::Const
		)
		.expect("generated dispatch row for the shape/method pair")
		.Surface,
		Wiring::Constants::Tile::Surface::Const,
		"dispatch surface"
	);

	assert!(
		Generated::RPC::Find_Gap(Wiring::Constants::Tile::Surface::Const)
			.is_none(),
		"the tile surface is not an explicit gap"
	);

	assert!(
		Generated::RPC::HANDLERS
			.iter()
			.any(|Row| Row.Shape == Wiring::Constants::Tile::Shape::Const),
		"handler table carries the shape"
	);

	assert!(
		Generated::RPC::DISPATCH
			.iter()
			.any(|Row| Row.Surface == Wiring::Constants::Tile::Surface::Const),
		"dispatch table carries the tile surface"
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

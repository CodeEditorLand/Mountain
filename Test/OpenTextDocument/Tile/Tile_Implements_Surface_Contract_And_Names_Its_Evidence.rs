//! # LibraryMountain::Test::OpenTextDocument::Tile::Tile_Implements_Surface_Contract_And_Names_Its_Evidence: Tile_Implements_Surface_Contract_And_Names_Its_Evidence

#[test]
fn Fn() {

	assert_eq!(Tile::TILE, "Mountain/VSCodeAPI/workspace/openTextDocument");

	assert_eq!(Tile::SURFACE, "VSCodeAPI/workspace/openTextDocument");

	assert_eq!(Tile::TILE, TILE);

	assert_eq!(Tile::SURFACE, SURFACE);

	assert_eq!(
		Tile.Handle(r#"["file:///a.ts"]"#).expect("handle"),

		Instruction("file:///a.ts")
	);

	assert!(
		EVIDENCE.iter().any(|Row| Row.contains("Model/ModelRouter.rs:125")),

		"{EVIDENCE:?}"
	);

	assert!(
		EVIDENCE.iter().any(|Row| Row.contains("DispatchMatch.rs:2987")),

		"{EVIDENCE:?}"
	);
}

use LibraryMountain::{
	Surface::Projection::Contract::Surface,
	VSCodeAPI::workspace::openTextDocument::{
		Contract::{
			EVENT::Const as EVENT,
			EVIDENCE::Const as EVIDENCE,
			SURFACE::Const as SURFACE,
			TILE::Const as TILE,
		},
		Effect::Relay::Fn as Relay,
		Struct as Tile,
	},
};

use crate::Support::Instruction::Fn as Instruction;

//! # LibraryMountain::Test::OpenTextDocument::Tile::Relay_Refuses_Invalid_Args: Relay_Refuses_Invalid_Args

#[test]
fn Fn() {

	let Error = Relay("not json").expect_err("invalid args must refuse");

	assert!(Error.starts_with("Invalid_Args:"), "{Error}");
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

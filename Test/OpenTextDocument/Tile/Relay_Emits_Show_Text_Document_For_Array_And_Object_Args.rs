//! # LibraryMountain::Test::OpenTextDocument::Tile::Relay_Emits_Show_Text_Document_For_Array_And_Object_Args: Relay_Emits_Show_Text_Document_For_Array_And_Object_Args

#[test]
fn Fn() {

	assert_eq!(
		Relay(r#"["file:///a.ts"]"#).expect("array args"),

		Instruction("file:///a.ts")
	);

	assert_eq!(
		Relay(r#"{"uri":"file:///b.ts"}"#).expect("object uri"),

		Instruction("file:///b.ts")
	);

	assert_eq!(
		Relay(r#"{"0":"file:///c.ts"}"#).expect("object index"),

		Instruction("file:///c.ts")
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

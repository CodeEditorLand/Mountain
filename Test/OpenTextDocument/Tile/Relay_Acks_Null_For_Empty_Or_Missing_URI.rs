//! # LibraryMountain::Test::OpenTextDocument::Tile::Relay_Acks_Null_For_Empty_Or_Missing_URI: Relay_Acks_Null_For_Empty_Or_Missing_URI

#[test]
fn Fn() {

	assert_eq!(Relay(r#"[""]"#).expect("empty uri"), "null");

	assert_eq!(Relay(r#"[]"#).expect("empty array"), "null");

	assert_eq!(Relay(r#"[42]"#).expect("non-string"), "null");

	assert_eq!(Relay(r#"{}"#).expect("empty object"), "null");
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

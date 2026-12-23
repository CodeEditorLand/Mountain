//! # LibraryMountain::Test::OpenTextDocument: `workspace.openTextDocument` tile tests
//!
//! ## Contract
//!
//! - `Relay_Emits_Show_Text_Document_For_Array_And_Object_Args`: proves the
//!   tile returns the `sky://window/showTextDocument` instruction for `[uri]`,
//!   `{"uri": uri}` and `{"0": uri}` arguments.
//! - `Relay_Acks_Null_For_Empty_Or_Missing_Uri`: proves an empty string, an
//!   empty array and a non-string first argument return the JSON `null` ack.
//! - `Relay_Refuses_Invalid_Args`: proves non-JSON arguments return
//!   `Invalid_Args:`.
//! - `Tile_Implements_Surface_Contract_And_Names_Its_Evidence`: proves `Tile`
//!   implements the generated `Surface` trait with the exact `TILE`/`SURFACE`
//!   identity and that `EVIDENCE` names the borrowed Mountain file and line.
//!
//! ## Limits
//!
//! - Pure decision tests: no Tauri `AppHandle` is constructed and no event is
//!   emitted.
//! - Requires `Water_Generated`; compiled out of the default feature set.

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

use LibraryMountain::{
	Generated::Index::Contract::Surface,
	VSCodeAPI::workspace::openTextDocument::{
		EVENT,
		EVIDENCE,
		Relay,
		SURFACE,
		TILE,
		Tile,
	},
};

/// The expected relay instruction for `URI`.
fn Instruction(URI:&str) -> String {
	serde_json::json!({ "event":EVENT, "payload":{ "uri":URI } }).to_string()
}

#[test]
fn Relay_Emits_Show_Text_Document_For_Array_And_Object_Args() {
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

#[test]
fn Relay_Acks_Null_For_Empty_Or_Missing_Uri() {
	assert_eq!(Relay(r#"[""]"#).expect("empty uri"), "null");

	assert_eq!(Relay(r#"[]"#).expect("empty array"), "null");

	assert_eq!(Relay(r#"[42]"#).expect("non-string"), "null");

	assert_eq!(Relay(r#"{}"#).expect("empty object"), "null");
}

#[test]
fn Relay_Refuses_Invalid_Args() {
	let Error = Relay("not json").expect_err("invalid args must refuse");

	assert!(Error.starts_with("Invalid_Args:"), "{Error}");
}

#[test]
fn Tile_Implements_Surface_Contract_And_Names_Its_Evidence() {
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

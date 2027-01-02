//! # LibraryMountain::IPC::WindServiceHandlers::Shared::LoggerRegistry::Test::LoggerRegistryRegistersListsAndDeregisters: logger registry registers, lists, deregisters and toggles visibility

#[test]
fn Logger_Registry_Registers_Lists_And_Deregisters() {
	Clear::Fn();

	RegisterFromArguments::Fn(&[
		json!("window"),
		json!({ "hidden": false, "name": "window" }),
	]);

	RegisterFromArguments::Fn(&[json!({ "hidden": true, "id": "ext" })]);

	let Listed = List::Fn();

	assert_eq!(Listed.len(), 2, "{Listed:?}");

	assert_eq!(Listed[0]["id"], json!("ext"));

	assert_eq!(Listed[1]["name"], json!("window"));

	DeregisterFromArguments::Fn(&[json!("window")]);

	assert_eq!(List::Fn().len(), 1);

	Deregister::Fn("missing");

	assert_eq!(List::Fn().len(), 1);

	assert_eq!(
		SetVisibilityFromArguments::Fn(&[
			json!({ "id": "window" }),
			json!(false)
		]),
		Some(("window".to_string(), false))
	);

	assert_eq!(Visibility::Fn("window"), Some(false));

	assert_eq!(
		SetVisibilityFromArguments::Fn(&[
			json!({ "path": "file:///logs/ext.log" }),
			json!(true)
		]),
		Some(("file:///logs/ext.log".to_string(), true))
	);

	assert_eq!(Visibility::Fn("file:///logs/ext.log"), Some(true));

	assert_eq!(SetVisibilityFromArguments::Fn(&[json!(123)]), None);

	assert_eq!(Visibility::Fn("window"), Some(false));

	Clear::Fn();

	assert!(List::Fn().is_empty());

	assert_eq!(Visibility::Fn("window"), None);
}

use serde_json::json;

use super::super::{
	Table::{
		Clear,
		Deregister,
		DeregisterFromArguments,
		List,
		RegisterFromArguments,
	},
	View::{SetVisibilityFromArguments, Visibility},
};

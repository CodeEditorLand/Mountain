//! # LibraryMountain::IPC::WindServiceHandlers::LoggerRegistry: registered loggers
//!
//! ## Contract
//!
//! - `Register(Name: String, Resource: Value)`: stores the logger resource
//!   under `Name` (replaces an existing entry).
//! - `Deregister(Name: &str)`: removes the logger resource; an unknown name is
//!   a no-op.
//! - `List() -> Vec<Value>`: every registered resource, sorted by name.
//! - `Register_From_Arguments(Arguments: &[Value])`: reads the logger name from
//!   `Arguments[0]` (a string, or an object `name`/`id`) and the resource from
//!   `Arguments[1]` when present (else the `Arguments[0]` object), registers
//!   it; a missing name logs a warning and does nothing.
//! - `Deregister_From_Arguments(Arguments: &[Value])`: removes the logger named
//!   by `Arguments[0]` (string or object `name`/`id`).
//! - `Clear()`: drops every registration and visibility record (tests).
//! - `Set_Visibility(Name: String, Visible: bool)`: records the logger's
//!   visibility flag; `Visibility(Name: &str) -> Option<bool>` reads it.
//! - `Set_Visibility_From_Arguments(Arguments: &[Value]) -> Option<(String,
//!   bool)>`: reads the logger name from `Arguments[0]` (string, object
//!   `name`/`id`, or URI object `path`) and the flag from `Arguments[1]`
//!   (defaults to `true`); stores it and returns it, or logs a warning and
//!   returns `None` when the name is missing.
//! - `MUST` keep registrations in memory for the process lifetime only.
//!
//! ## Limits
//!
//! - Does not open log files or route per-logger output; `logger:*` message
//!   methods still forward to Mountain's `vscode-log` channel.
//! - Does not validate the resource shape beyond the logger name.
//! - Visibility is stored per logger name and does not hide or filter forwarded
//!   `vscode-log` lines (Mountain has a single log channel).

use std::{
	collections::BTreeMap,
	sync::{Mutex, OnceLock},
};

use serde_json::Value;

use crate::dev_log;

/// Process-wide registered loggers keyed by logger name.
fn Registry() -> &'static Mutex<BTreeMap<String, Value>> {

	static Loggers:OnceLock<Mutex<BTreeMap<String, Value>>> = OnceLock::new();

	Loggers.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// Process-wide logger visibility flags keyed by logger name.
fn Visibility_Map() -> &'static Mutex<BTreeMap<String, bool>> {

	static Visible:OnceLock<Mutex<BTreeMap<String, bool>>> = OnceLock::new();

	Visible.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// Stores `Resource` under `Name`, replacing an existing entry.
pub fn Register(Name:String, Resource:Value) {

	if let Ok(mut Loggers) = Registry().lock() {
		let _ = Loggers.insert(Name, Resource);
	}
}

/// Removes the logger named `Name`; unknown names are a no-op.
pub fn Deregister(Name:&str) {

	if let Ok(mut Loggers) = Registry().lock() {
		let _ = Loggers.remove(Name);
	}
}

/// Returns every registered resource, sorted by logger name.
pub fn List() -> Vec<Value> {

	Registry()
		.lock()
		.map(|Loggers| Loggers.values().cloned().collect())
		.unwrap_or_default()
}

/// Drops every registration and visibility record (tests).
pub fn Clear() {

	if let Ok(mut Loggers) = Registry().lock() {
		Loggers.clear();
	}

	if let Ok(mut Visible) = Visibility_Map().lock() {
		Visible.clear();
	}
}

/// Records `Visible` for the logger named `Name`.
pub fn Set_Visibility(Name:String, Visible:bool) {

	if let Ok(mut Map) = Visibility_Map().lock() {
		let _ = Map.insert(Name, Visible);
	}
}

/// Returns the recorded visibility for `Name`, if any.
pub fn Visibility(Name:&str) -> Option<bool> {

	Visibility_Map().lock().ok().and_then(|Map| Map.get(Name).copied())
}

/// Reads `(logger, visible)` from `setVisibility` arguments, stores it, and
/// returns it; logs a warning and returns `None` without a logger name.
pub fn Set_Visibility_From_Arguments(
	Arguments:&[Value],
) -> Option<(String, bool)> {

	let First = Arguments.first()?;

	let Name = super::Arguments::Id_Of(First).or_else(|| {
		First
			.get("path")
			.and_then(Value::as_str)
			.filter(|Path| !Path.is_empty())
			.map(String::from)
	});

	let Some(Name) = Name else {
		dev_log!(
			"vscode-log",

			"warn: [LoggerRegistry] setVisibility without a logger name"
		);

		return None;
	};

	let Visible = Arguments.get(1).and_then(Value::as_bool).unwrap_or(true);

	Set_Visibility(Name.clone(), Visible);

	Some((Name, Visible))
}

/// Registers a logger from `registerLogger`/`createLogger` arguments.
pub fn Register_From_Arguments(Arguments:&[Value]) {

	let Some(Name) = Arguments.first().and_then(super::Arguments::Id_Of) else {
		dev_log!(
			"vscode-log",

			"warn: [LoggerRegistry] register/createLogger without a logger name"
		);

		return;
	};

	let Resource = Arguments
		.get(1)
		.cloned()
		.or_else(|| {
			Arguments.first().filter(|First| First.is_object()).cloned()
		})
		.unwrap_or_else(|| serde_json::json!({ "name": Name }));

	Register(Name, Resource);
}

/// Deregisters a logger from `deregisterLogger` arguments.
pub fn Deregister_From_Arguments(Arguments:&[Value]) {

	let Some(Name) = Arguments.first().and_then(super::Arguments::Id_Of) else {
		dev_log!(
			"vscode-log",

			"warn: [LoggerRegistry] deregisterLogger without a logger name"
		);

		return;
	};

	Deregister(&Name);
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::*;

	#[test]
	fn Logger_Registry_Registers_Lists_And_Deregisters() {
		Clear();

		Register_From_Arguments(&[
			json!("window"),

			json!({ "hidden": false, "name": "window" }),
		]);

		Register_From_Arguments(&[json!({ "hidden": true, "id": "ext" })]);

		let Listed = List();

		assert_eq!(Listed.len(), 2, "{Listed:?}");

		assert_eq!(Listed[0]["id"], json!("ext"));

		assert_eq!(Listed[1]["name"], json!("window"));

		Deregister_From_Arguments(&[json!("window")]);

		assert_eq!(List().len(), 1);

		Deregister("missing");

		assert_eq!(List().len(), 1);

		assert_eq!(
			Set_Visibility_From_Arguments(&[
				json!({ "id": "window" }),

				json!(false)
			]),

			Some(("window".to_string(), false))
		);

		assert_eq!(Visibility("window"), Some(false));

		assert_eq!(
			Set_Visibility_From_Arguments(&[
				json!({ "path": "file:///logs/ext.log" }),

				json!(true)
			]),

			Some(("file:///logs/ext.log".to_string(), true))
		);

		assert_eq!(Visibility("file:///logs/ext.log"), Some(true));

		assert_eq!(Set_Visibility_From_Arguments(&[json!(123)]), None);

		assert_eq!(Visibility("window"), Some(false));

		Clear();

		assert!(List().is_empty());

		assert_eq!(Visibility("window"), None);
	}
}

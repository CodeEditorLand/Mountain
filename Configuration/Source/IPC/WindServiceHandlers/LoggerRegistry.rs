//! # Mountain::IPC::WindServiceHandlers::LoggerRegistry: registered loggers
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
//! - `Clear()`: drops every registration (tests).
//! - `MUST` keep registrations in memory for the process lifetime only.
//!
//! ## Limits
//!
//! - Does not open log files or route per-logger output; `logger:*` message
//!   methods still forward to Mountain's `vscode-log` channel.
//! - Does not validate the resource shape beyond the logger name.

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

/// Drops every registration (tests).
pub fn Clear() {

	if let Ok(mut Loggers) = Registry().lock() {
		Loggers.clear();
	}
}

/// Extracts the logger name from `Arguments[0]` (string or object
/// `name`/`id`).
fn Name_Of(Arguments:&[Value]) -> Option<String> {

	match Arguments.first()? {
		Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

		Value::Object(Object) => {
			Object
				.get("name")
				.or_else(|| Object.get("id"))
				.and_then(Value::as_str)
				.filter(|Name| !Name.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}

/// Registers a logger from `registerLogger`/`createLogger` arguments.
pub fn Register_From_Arguments(Arguments:&[Value]) {

	let Some(Name) = Name_Of(Arguments) else {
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

	let Some(Name) = Name_Of(Arguments) else {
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

		Clear();

		assert!(List().is_empty());
	}
}

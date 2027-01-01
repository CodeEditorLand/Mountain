//! # LibraryMountain::IPC::WindServiceHandlers::Process::MCP::Install: store an installed server

/// Stores `Server` under its id and returns the stored object.
pub(super) fn Fn(
	Guard: &mut Registry::MCPRegistryRow,

	Server: Value,
) -> Result<Value, String> {
	let Value::Object(mut Object) = Server else {
		return Err("install: server must be an object".to_string());
	};

	let ID = Object
		.get("id")
		.or_else(|| Object.get("name"))
		.and_then(Value::as_str)
		.filter(|ID| !ID.is_empty())
		.map(str::to_string)
		.unwrap_or_else(Hosted::Identity::UUID::Mint_Simple);

	let _ = Object.insert("id".to_string(), json!(ID));

	let Stored = Value::Object(Object);

	if !Guard.Installed.contains_key(&ID) {
		Guard.Order.push(ID.clone());
	}

	let _ = Guard.Installed.insert(ID, Stored.clone());

	Ok(Stored)
}

use serde_json::{Value, json};

use super::Registry;

//! # Mountain::IPC::WindServiceHandlers::Mcp: MCP management channels
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers the
//!   MCP channels the vanilla workbench requests:
//!   - `mcpManagement:{getInstalled, install, installFromGallery, uninstall,
//!     updateMetadata, getGalleryServers, getLatest}`;
//!   - `mcpWorkbenchManagement:{getInstalled, getLocalServers, install,
//!     uninstall}`;
//!   - `mcpGalleryManifest:{setMcpGalleryManifest, getMcpGalleryManifest}`;
//!   - `NativeMcpDiscoveryHelper:load` → `{ "servers": [...] }`;
//!   - `mcpGateway:*` returns `None` (no gateway methods; the dispatch arm
//!     answers `Method not found: mcpGateway.<method>`).
//! - `MUST` key installed servers by `id` (server `id` or `name`, else a fresh
//!   uuid), keep insertion order, and return the stored server object with its
//!   `id` from `install`/`installFromGallery`.
//! - `MUST` answer `[]` for `getGalleryServers` (no gallery client is
//!   configured) and `null` for `getLatest` when the gallery manifest has no
//!   matching entry.
//! - `Clear()` drops installed servers and the gallery manifest (tests).
//!
//! ## Limits
//!
//! - Installed servers are process-local: Mountain does not spawn MCP servers,
//!   write configuration files or persist the registry across restarts.
//! - `install`/`installFromGallery` record metadata only; `uninstall` removes
//!   the record by id/name.
//! - `getGalleryServers` never reaches the network; `getLatest` reads the
//!   stored gallery manifest only.

use std::sync::{Mutex, OnceLock};

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

/// In-memory MCP registry: installed servers plus the gallery manifest.
struct Registry {
	Installed:BBTreeMap<String, Value>,

	/// Installed server ids in insertion order (lists `Installed`).
	Order:Vec<String>,

	Manifest:Option<Value>,
}

impl Registry {
	fn New() -> Self {
		Self { Installed:BBTreeMap::new(), Order:Vec::new(), Manifest:None }
	}

	fn List(&self) -> Vec<Value> {
		self.Order
			.iter()
			.filter_map(|Id| self.Installed.get(Id).cloned())
			.collect()
	}

	fn Remove(&mut self, Id:&str) {
		let _ = self.Installed.remove(Id);

		self.Order.retain(|Each| Each != Id);
	}
}

/// The process-wide MCP registry.
fn State() -> &'static Mutex<Registry> {
	static Registry:OnceLock<Mutex<Registry>> = OnceLock::new();

	Registry.get_or_init(|| Mutex::new(Registry::New()))
}

/// Drops installed servers and the gallery manifest (tests).
pub fn Clear() {
	if let Ok(mut Guard) = State().lock() {
		*Guard = Registry::New();
	}
}

/// Extracts a server id from a string or `{ id | name }` object.
fn Id_Of(Value:&Value) -> Option<String> {
	match Value {
		Value::String(Id) if !Id.is_empty() => Some(Id.clone()),

		Value::Object(Object) => {
			Object
				.get("id")
				.or_else(|| Object.get("name"))
				.and_then(Value::as_str)
				.filter(|Id| !Id.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}

/// Stores `Server` under its id and returns the stored object.
fn Install(Guard:&mut Registry, Server:Value) -> Result<Value, String> {
	let Value::Object(mut Object) = Server else {
		return Err("install: server must be an object".to_string());
	};

	let Id = Object
		.get("id")
		.or_else(|| Object.get("name"))
		.and_then(Value::as_str)
		.filter(|Id| !Id.is_empty())
		.map(str::to_string)
		.unwrap_or_else(|| uuid::Uuid::new_v4().simple().to_string());

	let _ = Object.insert("id".to_string(), json!(Id));

	let Stored = Value::Object(Object);

	if !Guard.Installed.contains_key(&Id) {
		Guard.Order.push(Id.clone());
	}

	let _ = Guard.Installed.insert(Id, Stored.clone());

	Ok(Stored)
}

/// Dispatches one MCP channel command, or `None` when unknown.
pub fn Route(
	Command:&str,
	Arguments:&[Value],
) -> Option<Result<Value, String>> {
	let (Channel, Method) = Command.split_once(':')?;

	let Ok(mut Guard) = State().lock() else {
		return Some(Err(format!("{}: MCP registry unavailable", Method)));
	};

	match (Channel, Method) {
		("mcpManagement", "getInstalled")
		| ("mcpWorkbenchManagement", "getInstalled")
		| ("mcpWorkbenchManagement", "getLocalServers") => {
			Some(Ok(Value::Array(Guard.List())))
		},

		("mcpManagement", "install")
		| ("mcpWorkbenchManagement", "install") => {
			let Some(Server) = Arguments.first().cloned() else {
				return Some(Err(
					"install: server argument required".to_string()
				));
			};

			Some(Install(&mut Guard, Server))
		},

		("mcpManagement", "installFromGallery") => {
			let Some(Extension) = Arguments.first().cloned() else {
				return Some(Err(
					"installFromGallery: extension argument required"
						.to_string(),
				));
			};

			let Value::Object(mut Object) = Extension else {
				return Some(Err(
					"installFromGallery: extension must be an object"
						.to_string(),
				));
			};

			let _ = Object.insert("source".to_string(), json!("gallery"));

			Some(Install(&mut Guard, Value::Object(Object)))
		},

		("mcpManagement", "uninstall")
		| ("mcpWorkbenchManagement", "uninstall") => {
			let Some(Id) = Arguments.first().and_then(Id_Of) else {
				return Some(Err(
					"uninstall: server id or name required".to_string()
				));
			};

			Guard.Remove(&Id);

			Some(Ok(Value::Null))
		},

		("mcpManagement", "updateMetadata") => {
			let Some(Id) = Arguments.first().and_then(Id_Of) else {
				return Some(Err(
					"updateMetadata: server id or name required".to_string()
				));
			};

			let Some(Stored) = Guard.Installed.get(&Id).cloned() else {
				return Some(Err(format!(
					"updateMetadata: server '{}' not installed",
					Id
				)));
			};

			let mut Updated = Stored;

			if let Some(Metadata) = Arguments.get(1) {
				if let Value::Object(Fields) = Metadata {
					if let Value::Object(Object) = &mut Updated {
						for (Key, Field) in Fields {
							let _ = Object.insert(Key.clone(), Field.clone());
						}
					}
				}
			}

			let _ = Guard.Installed.insert(Id, Updated.clone());

			Some(Ok(Updated))
		},

		("mcpManagement", "getGalleryServers") => {
			Some(Ok(Value::Array(Vec::new())))
		},

		("mcpManagement", "getLatest") => {
			let Some(Name) = Arguments.first().and_then(Id_Of) else {
				return Some(
					Err("getLatest: server name required".to_string()),
				);
			};

			let Latest = Guard
				.Manifest
				.as_ref()
				.and_then(|Manifest| {
					Manifest.get("servers").and_then(Value::as_array).and_then(
						|Servers| {
							Servers
								.iter()
								.find(|Server| {
									Server
										.get("name")
										.or_else(|| Server.get("id"))
										.and_then(Value::as_str)
										== Some(Name.as_str())
								})
								.cloned()
						},
					)
				})
				.unwrap_or(Value::Null);

			Some(Ok(Latest))
		},

		("mcpGalleryManifest", "setMcpGalleryManifest") => {
			Guard.Manifest = Arguments.first().cloned();

			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Mcp:ManifestSet",
			)))
		},

		("mcpGalleryManifest", "getMcpGalleryManifest") => {
			Some(Ok(Guard.Manifest.clone().unwrap_or(Value::Null)))
		},

		("NativeMcpDiscoveryHelper", "load") => {
			Some(Ok(json!({ "servers": Guard.List() })))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Mcp_Registry_Installs_Lists_Updates_And_Uninstalls() {
		Clear();

		let Installed = Route(
			"mcpManagement:install",
			&[json!({ "command": "npx", "name": "filesystem" })],
		)
		.expect("install arm")
		.expect("install ok");

		assert_eq!(Installed["id"], json!("filesystem"));

		assert_eq!(
			Route("mcpManagement:getInstalled", &[])
				.expect("list arm")
				.expect("list ok")
				.as_array()
				.expect("array")
				.len(),
			1
		);

		assert_eq!(
			Route("mcpWorkbenchManagement:getLocalServers", &[])
				.expect("local arm")
				.expect("local ok")
				.as_array()
				.expect("array")
				.len(),
			1
		);

		let Updated = Route(
			"mcpManagement:updateMetadata",
			&[json!("filesystem"), json!({ "version": "1.2.3" })],
		)
		.expect("update arm")
		.expect("update ok");

		assert_eq!(Updated["version"], json!("1.2.3"));

		Route(
			"mcpGalleryManifest:setMcpGalleryManifest",
			&[
				json!({ "servers": [{ "name": "filesystem", "version": "2.0.0" }] }),
			],
		)
		.expect("manifest arm")
		.expect("manifest ok");

		let Latest = Route("mcpManagement:getLatest", &[json!("filesystem")])
			.expect("latest arm")
			.expect("latest ok");

		assert_eq!(Latest["version"], json!("2.0.0"));

		assert_eq!(
			Route("mcpManagement:getLatest", &[json!("missing")])
				.expect("latest arm")
				.expect("latest ok"),
			Value::Null
		);

		assert_eq!(
			Route("mcpManagement:getGalleryServers", &[])
				.expect("gallery arm")
				.expect("gallery ok"),
			json!([])
		);

		Route("mcpManagement:uninstall", &[json!("filesystem")])
			.expect("uninstall arm")
			.expect("uninstall ok");

		assert!(
			Route("mcpManagement:getInstalled", &[])
				.expect("list arm")
				.expect("list ok")
				.as_array()
				.expect("array")
				.is_empty()
		);

		assert!(Route("mcpGateway:anything", &[]).is_none());

		Clear();
	}
}

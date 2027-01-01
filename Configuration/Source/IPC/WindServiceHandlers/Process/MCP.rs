//! # LibraryMountain::IPC::WindServiceHandlers::Process::MCP: MCP management channels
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
//!   - `NativeMCPDiscoveryHelper:load` → `{ "servers": [...] }`;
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
//! - Mountain does not connect or transport MCP servers either: the ext-host
//!   `$startMcp`/`$stopMcp`/`$sendMessage`/`$resolveMcpLaunch` transport routes
//!   are driven by the workbench's own `MainThreadMCP` over the
//!   renderer/ext-host RPC, and `MainThreadServices` records only the
//!   state/messages/logs reported back.
//! - `install`/`installFromGallery` record metadata only; `uninstall` removes
//!   the record by id/name.
//! - `getGalleryServers` never reaches the network; `getLatest` reads the
//!   stored gallery manifest only.

#[path = "MCP/Registry.rs"]
mod Registry;

#[path = "MCP/State.rs"]
mod State;

#[path = "MCP/Clear.rs"]
mod Clear;

#[path = "MCP/Install.rs"]
mod Install;

/// Dispatches one MCP channel command, or `None` when unknown.
pub fn Route(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {

	let (Channel, Method) = Command.split_once(':')?;

	let Ok(mut Guard) = State::Fn().lock() else {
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

			Some(Install::Fn(&mut Guard, Server))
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

			Some(Install::Fn(&mut Guard, Value::Object(Object)))
		},

		("mcpManagement", "uninstall")

		| ("mcpWorkbenchManagement", "uninstall") => {
			let Some(ID) = Arguments.first().and_then(
				crate::IPC::WindServiceHandlers::Dispatch::Arguments::ID_Of,
			) else {
				return Some(Err(
					"uninstall: server id or name required".to_string()
				));
			};

			Guard.Remove(&ID);

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"MCP:Uninstalled",
				),
			))
		},

		("mcpManagement", "updateMetadata") => {
			let Some(ID) = Arguments.first().and_then(
				crate::IPC::WindServiceHandlers::Dispatch::Arguments::ID_Of,
			) else {
				return Some(Err(
					"updateMetadata: server id or name required".to_string()
				));
			};

			let Some(Stored) = Guard.Installed.get(&ID).cloned() else {
				return Some(Err(format!(
					"updateMetadata: server '{}' not installed",

					ID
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

			let _ = Guard.Installed.insert(ID, Updated.clone());

			Some(Ok(Updated))
		},

		("mcpManagement", "getGalleryServers") => {
			Some(Ok(Value::Array(Vec::new())))
		},

		("mcpManagement", "getLatest") => {
			let Some(Name) = Arguments.first().and_then(
				crate::IPC::WindServiceHandlers::Dispatch::Arguments::ID_Of,
			) else {
				return Some(
					Err("getLatest: server name required".to_string()),
				);
			};

			Some(Ok(Guard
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
				.unwrap_or(Value::Null)))
		},

		("mcpGalleryManifest", "setMcpGalleryManifest") => {
			Guard.Manifest = Arguments.first().cloned();

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"MCP:ManifestSet",
				),
			))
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
#[path = "MCP/Test.rs"]
mod Test;

use serde_json::{Value, json};

pub use Clear::Fn as Clear;

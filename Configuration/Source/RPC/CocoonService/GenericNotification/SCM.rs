//! # LibraryMountain::RPC::CocoonService::GenericNotification::SCM: source-control notifications
//!
//! ## Contract
//!
//! - Declares `RegisterSCMProvider`, `RegisterSCMResourceGroup`,
//!   `UpdateSCMGroup` and `UnregisterSCMProvider`, the legacy notification
//!   handlers for the SCM provider, group and unregistration methods.
//! - `MUST` keep these methods out of the generic provider branch so
//!   `register_scm_provider` and `register_scm_resource_group` are never
//!   swallowed by `LanguageProviders::Dispatch::Fn`.
//!
//! ## Limits
//!
//! - Mirrors the active Vine notification handlers through
//!   `MountainEnvironment` rather than constructing a `VineHost`; it does not
//!   call Vine directly.
//!
//! Implementation detail: the shared parsing and URI helpers are used by
//! several children, so they live here rather than at their own addresses.
use serde_json::Value;

/// Handles `register_scm_provider`.
pub mod RegisterSCMProvider;

/// Handles `register_scm_resource_group`.
pub mod RegisterSCMResourceGroup;

/// Handles `update_scm_group`.
pub mod UpdateSCMGroup;

/// Handles `unregister_scm_provider`.
pub mod UnregisterSCMProvider;

/// Returns the first present string field among `Keys`, else `""`.
fn TextField(Params:&Value, Keys:&[&str]) -> String {
	for Key in Keys {
		if let Some(Value) = Params.get(*Key) {
			return Value.as_str().unwrap_or("").to_string();
		}
	}

	String::new()
}

/// Returns the first present numeric field among `Keys`, else `None`.
fn OptionalNumberField(Params:&Value, Keys:&[&str]) -> Option<u64> {
	for Key in Keys {
		if let Some(Value) = Params.get(*Key) {
			return Value.as_u64();
		}
	}

	None
}

/// Derives a stable `u32` provider handle from an identifier using the same
/// wrapping x31 byte fold as the active SCM handlers.
fn HandleFor(Identifier:&str) -> u32 {
	Identifier
		.as_bytes()
		.iter()
		.fold(0u32, |Acc, Byte| Acc.wrapping_mul(31).wrapping_add(*Byte as u32))
}

/// Rebuilds a full URL string from a VS Code `URIComponents` JSON object
/// (`{ scheme, authority, path, query, fragment }`). Returns `None` when the
/// scheme field is absent or empty.
fn BuildURLFromComponents(
	Components:&serde_json::Map<String, Value>,
) -> Option<String> {
	let Scheme = Components.get("scheme").and_then(Value::as_str)?;

	if Scheme.is_empty() {
		return None;
	}

	let Authority =
		Components.get("authority").and_then(Value::as_str).unwrap_or("");

	let Path = Components.get("path").and_then(Value::as_str).unwrap_or("");

	let Query = Components.get("query").and_then(Value::as_str).unwrap_or("");

	let Fragment =
		Components.get("fragment").and_then(Value::as_str).unwrap_or("");

	let mut URL = format!("{}://{}{}", Scheme, Authority, Path);

	if !Query.is_empty() {
		URL.push('?');

		URL.push_str(Query);
	}

	if !Fragment.is_empty() {
		URL.push('#');

		URL.push_str(Fragment);
	}

	Some(URL)
}

/// Converts the notification `rootUri`/`root_uri` value into the string the
/// `CreateSourceControl` DTO expects, falling back to `file:///`.
fn ResolveRootURI(RootURI:&Value) -> String {
	match RootURI {
		Value::String(Text) => Text.clone(),

		Value::Object(Components) => {
			BuildURLFromComponents(Components)
				.or_else(|| {
					Components
						.get("external")
						.and_then(Value::as_str)
						.map(str::to_string)
				})
				.or_else(|| {
					Components
						.get("path")
						.and_then(Value::as_str)
						.filter(|Path| Path.starts_with('/'))
						.map(|Path| format!("file://{}", Path))
				})
				.unwrap_or_else(|| "file:///".to_string())
		},

		_ => "file:///".to_string(),
	}
}

/// Replaces the provider group's marker resources from a `resourceStates`
/// payload, mirroring `Vine::Server::VineHostImpl::UpdateSCMGroupMarkers`.
fn PersistGroupMarkers(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	SCMHandle:u32,

	GroupID:&str,

	ResourceStates:&Value,
) {
	use std::collections::HashMap;

	use Common::SourceControlManagement::DTO::Resource;

	let mut DTOList:Vec<Resource::Struct> = Vec::new();

	if let Some(Array) = ResourceStates.as_array() {
		for Raw in Array {
			let ResourceURI = Raw
				.get("resourceUri")
				.or_else(|| Raw.get("sourceUri"))
				.or_else(|| Raw.get("uri"))
				.cloned()
				.unwrap_or(Value::Null);

			if ResourceURI.is_null() {
				continue;
			}

			let Decorations = Raw
				.get("decorations")
				.cloned()
				.unwrap_or_else(|| Value::Object(serde_json::Map::new()));

			DTOList.push(Resource::Struct {
				Decorations,

				GroupIdentifier:GroupID.to_string(),

				ProviderHandle:SCMHandle,

				ResourceURI,
			});
		}
	}

	let _ = Environment
		.ApplicationState
		.Feature
		.Markers
		.SourceControlManagementResources
		.update_or_insert(
			u64::from(SCMHandle),
			HashMap::new(),
			|_, GroupsForProvider, _| {
				GroupsForProvider.insert(GroupID.to_string(), DTOList);
			},
		);
}

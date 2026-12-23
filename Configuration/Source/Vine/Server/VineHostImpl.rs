//! # LibraryMountain::Vine::Server::VineHostImpl: renderer emitter and SCM markers
//!
//! ## Contract
//!
//! - `TauriRendererEmitter::New(<Handle>) -> Self`: wraps a Tauri `AppHandle`;
//!   `Emit(<Channel>, <Payload>)` forwards the event through the renderer
//!   transport port (`Transport::RendererAdapter::Emit_On`).
//! - `UpdateSCMGroupMarkers(<RunTime>, <SCMHandle>, <GroupID>,
//!   <ResourceStates>)`: reads resource objects from an array payload
//!   (`resourceUri`, else `sourceUri`, else `uri`), skips entries with no URI,
//!   and replaces the provider group's marker list.
//! - `MUST NOT` panic on a non-array payload: the `match` on `as_array` treats
//!   `None` as an empty list.
//!
//! ## Limits
//!
//! - `Emit` discards the transport emit result because the `RendererEmitter`
//!   trait returns `()`; a delivery failure is invisible to the caller.
//! - `UpdateSCMGroupMarkers` discards the registry update result and does not
//!   report malformed entries beyond skipping a missing URI.

use std::{collections::HashMap, sync::Arc};

use Common::SourceControlManagement::DTO::Resource;
use serde_json::Value;
use tauri::AppHandle;

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Transport::RendererAdapter::Emit_On,
};

/// Satisfies `Vine::Host::RendererEmitter` by forwarding events to a
/// Tauri `AppHandle`.
pub struct TauriRendererEmitter {
	/// The Tauri handle used for every emitted event.
	Handle:AppHandle,
}

impl TauriRendererEmitter {
	/// Creates a new `TauriRendererEmitter` wrapping the given `AppHandle`.
	pub fn New(Handle:AppHandle) -> Self { Self { Handle } }
}

impl Vine::Host::RendererEmitter for TauriRendererEmitter {
	/// Emits an event on the given Tauri channel with the provided payload.
	fn Emit(&self, Channel:&str, Payload:Value) {
		let _ = Emit_On(&self.Handle, Channel, Payload);
	}
}

/// Replaces the SCM group's marker resources from a JSON array payload.
pub fn UpdateSCMGroupMarkers(
	RunTime:&Arc<ApplicationRunTime>,

	SCMHandle:u32,

	GroupID:&str,

	ResourceStates:&Value,
) {
	let mut DTOList:Vec<Resource::Struct> = Vec::new();

	match ResourceStates.as_array() {
		Some(Array) => {
			for Raw in Array {
				let ResourceURI = M!(Raw
					|> Key("resourceUri")
					|> Clone
					|> Or_Else(|| M!(Raw |> Key("sourceUri") |> Clone))
					|> Or_Else(|| M!(Raw |> Key("uri") |> Clone))
					|> Null);

				if ResourceURI.is_null() {
					continue;
				}

				DTOList.push(Resource::Struct {
					Decorations:M!(Raw
					|> Key("decorations")
					|> Clone
					|> Or(Value::Object(serde_json::Map::new()))),
					GroupIdentifier:GroupID.to_string(),
					ProviderHandle:SCMHandle,
					ResourceURI,
				});
			}
		},

		None => {},
	}

	let _ = RunTime
		.Environment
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

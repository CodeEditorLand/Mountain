//! # Vine::Server::VineHostImpl: the renderer emitter
//!
//! ## What this is
//!
//! `TauriRendererEmitter` satisfies `::Vine::Host::RendererEmitter` by
//! forwarding each event to a Tauri `AppHandle`; the file also carries
//! `UpdateScmGroupMarkers`.
//!
//! ## What it refuses
//!
//! - A delivery failure: the `Emit` trait method returns nothing, so the result
//!   of the underlying Tauri emit is discarded and this emitter cannot tell its
//!   caller that the renderer never received the event.

use std::{collections::HashMap, sync::Arc};

use CommonLibrary::SourceControlManagement::DTO::Resource;
use serde_json::Value;
use tauri::{AppHandle, Emitter};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

/// Satisfies `::Vine::Host::RendererEmitter` by forwarding events to a
/// Tauri `AppHandle`.
pub struct TauriRendererEmitter {
	Handle:AppHandle,
}

impl TauriRendererEmitter {
	/// Creates a new `TauriRendererEmitter` wrapping the given `AppHandle`.
	pub fn New(Handle:AppHandle) -> Self { Self { Handle } }
}

impl ::Vine::Host::RendererEmitter for TauriRendererEmitter {
	/// Emits an event on the given Tauri channel with the provided payload.
	fn Emit(&self, Channel:&str, Payload:Value) {
		let _ = self.Handle.emit(Channel, Payload);
	}
}

/// Updates scm group markers.
pub fn UpdateScmGroupMarkers(
	RunTime:&Arc<ApplicationRunTime>,

	ScmHandle:u32,

	GroupID:&str,

	ResourceStates:&Value,
) {
	let mut Resources = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Markers
		.SourceControlManagementResources
		.lock();

	let GroupsForProvider =
		Resources.entry(ScmHandle).or_insert_with(HashMap::new);

	let mut DtoList:Vec<Resource::Struct> = Vec::new();

	match ResourceStates.as_array() {
		Some(Array) => {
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

				DtoList.push(Resource::Struct {
					ProviderHandle:ScmHandle,
					GroupIdentifier:GroupID.to_string(),
					ResourceURI,
					Decorations,
				});
			}
		},

		None => {},
	}

	GroupsForProvider.insert(GroupID.to_string(), DtoList);
}

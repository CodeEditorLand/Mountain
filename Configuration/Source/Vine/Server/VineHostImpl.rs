//! # Vine::Server::VineHostImpl: the renderer emitter
//!
//! ## What this is
//!
//! `TauriRendererEmitter` satisfies `::Vine::Host::RendererEmitter` by
//! forwarding each event to a Tauri `AppHandle`; the file also carries
//! `UpdateSCMGroupMarkers`.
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

				let Decorations = M!(Raw
					|> Key("decorations")
					|> Clone
					|> Or(Value::Object(serde_json::Map::new())));

				DTOList.push(Resource::Struct {
					ProviderHandle:SCMHandle,
					GroupIdentifier:GroupID.to_string(),
					ResourceURI,
					Decorations,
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

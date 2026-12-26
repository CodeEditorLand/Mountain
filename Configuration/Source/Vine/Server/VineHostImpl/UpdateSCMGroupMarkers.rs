//! # LibraryMountain::Vine::Server::VineHostImpl::UpdateSCMGroupMarkers: SCM markers
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <SCMHandle>, <GroupID>, <ResourceStates>)`: reads resource
//!   objects from an array payload (`resourceUri`, else `sourceUri`, else
//!   `uri`), skips entries with no URI, and replaces the provider group's
//!   marker list.
//! - `MUST NOT` panic on a non-array payload: the `match` on `as_array` treats
//!   `None` as an empty list.
//!
//! ## Limits
//!
//! - Discards the registry update result and does not report malformed entries
//!   beyond skipping a missing URI.

/// Replaces the SCM group's marker resources from a JSON array payload.
#[cfg(not(feature = "ReactorDiagnostics"))]
pub fn Fn(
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

/// Replaces the SCM group's marker resources from a JSON array payload.
///
/// # Reactor mode
///
/// Under `ReactorDiagnostics` this is an `async fn`: the group resource list
/// is replaced through a typed markers command.
#[cfg(feature = "ReactorDiagnostics")]
pub async fn Fn(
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

	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Markers
		.Handle
		.SetGroupResources(u64::from(SCMHandle), GroupID.to_string(), DTOList)
		.await;
}

use std::{collections::HashMap, sync::Arc};

use Common::SourceControlManagement::DTO::Resource;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;

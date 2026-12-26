//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SCM::PersistGroupMarkers: group marker persistence

/// Replaces the provider group's marker resources from a `resourceStates`
/// payload, mirroring `Vine::Server::VineHostImpl::UpdateSCMGroupMarkers::Fn`.
#[cfg(not(feature = "ReactorDiagnostics"))]
pub(in super::super) fn Fn(
	Environment:&MountainEnvironment,

	SCMHandle:u32,

	GroupID:&str,

	ResourceStates:&Value,
) {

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

			DTOList.push(Resource::Struct {
				Decorations:Raw
					.get("decorations")
					.cloned()
					.unwrap_or_else(|| Value::Object(serde_json::Map::new())),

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

	use std::collections::HashMap;

	use Common::SourceControlManagement::DTO::Resource;
}

/// Replaces the provider group's marker resources from a `resourceStates`
/// payload, mirroring `Vine::Server::VineHostImpl::UpdateSCMGroupMarkers::Fn`.
///
/// # Reactor mode
///
/// Under `ReactorDiagnostics` this is an `async fn`: the group resource list
/// is replaced through a typed markers command.
#[cfg(feature = "ReactorDiagnostics")]
pub(in super::super) async fn Fn(
	Environment:&MountainEnvironment,

	SCMHandle:u32,

	GroupID:&str,

	ResourceStates:&Value,
) {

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

			DTOList.push(Resource::Struct {
				Decorations:Raw
					.get("decorations")
					.cloned()
					.unwrap_or_else(|| Value::Object(serde_json::Map::new())),

				GroupIdentifier:GroupID.to_string(),

				ProviderHandle:SCMHandle,

				ResourceURI,
			});
		}
	}

	Environment
		.ApplicationState
		.Feature
		.Markers
		.Handle
		.SetGroupResources(u64::from(SCMHandle), GroupID.to_string(), DTOList)
		.await;
}

#[cfg(feature = "ReactorDiagnostics")]
use Common::SourceControlManagement::DTO::Resource;

use serde_json::Value;

use crate::Environment::MountainEnvironment::MountainEnvironment;

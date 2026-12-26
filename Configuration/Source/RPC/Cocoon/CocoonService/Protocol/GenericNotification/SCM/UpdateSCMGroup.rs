//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SCM::UpdateSCMGroup: `update_scm_group`
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: resolves `scmHandle` / `scm_handle` or the
//!   `<scm_handle>/<group_id>` prefix of `groupHandle` / `group_handle`,
//!   `groupId` from that suffix or the flat `groupId` / `group_id` fallback,
//!   `providerId` / `provider_id` and `resourceStates` / `resource_states`
//!   (defaulting to an empty array). Skips when no handle and no provider id
//!   resolve, or when the group id is empty.
//! - `MUST` persist the marker snapshot when a numeric handle resolves
//!   (mechanism: `PersistGroupMarkers` before the emit).
//! - `MUST` emit `sky://scm/updateGroup` with `{groupHandle, groupId,
//!   providerId, resourceStates, scmHandle}`.
//!
//! ## Limits
//!
//! - Does not validate `resourceStates`; entries without a URI are skipped when
//!   persisting.
//! - Does not persist when only `providerId` is present and no numeric
//!   `scmHandle` resolves; the renderer event is still emitted.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is not returned to the caller.

/// Update an SCM group's resource states from legacy notification parameters.
pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let DirectHandle =
		OptionalNumberField(&Params, &["scmHandle", "scm_handle"])
			.map(|Handle| Handle as u32);

	let GroupHandle = TextField(&Params, &["groupHandle", "group_handle"]);

	let ProviderID = TextField(&Params, &["providerId", "provider_id"]);

	let FlatGroupID = TextField(&Params, &["groupId", "group_id"]);

	let ResourceStates = Params
		.get("resourceStates")
		.or_else(|| Params.get("resource_states"))
		.cloned()
		.unwrap_or_else(|| json!([]));

	let (HandleFromString, GroupIDFromHandle) =
		match GroupHandle.split_once('/') {
			Some((Handle, Group)) => {
				(Handle.parse::<u32>().ok(), Group.to_string())
			},

			None => (None, String::new()),
		};

	let SCMHandle = DirectHandle.or(HandleFromString);

	let GroupID = match GroupIDFromHandle.is_empty() {
		true => FlatGroupID,

		false => GroupIDFromHandle,
	};

	if SCMHandle.is_none() && ProviderID.is_empty() {
		dev_log!(
			"grpc",
			"[SCMGroup] skip: Missing_Handle (scm_handle={:?} \
			 group_handle={:?} group={:?})",
			SCMHandle,
			GroupHandle,
			GroupID
		);

		return;
	}

	if GroupID.is_empty() {
		dev_log!(
			"grpc",
			"[SCMGroup] skip: Missing_Group (scm_handle={:?} \
			 group_handle={:?} group={:?})",
			SCMHandle,
			GroupHandle,
			GroupID
		);

		return;
	}

	if let Some(Handle) = SCMHandle {
		#[cfg(not(feature = "ReactorDiagnostics"))]
		PersistGroupMarkers(Environment, Handle, &GroupID, &ResourceStates);

		#[cfg(feature = "ReactorDiagnostics")]
		PersistGroupMarkers(Environment, Handle, &GroupID, &ResourceStates)
			.await;
	}

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Environment.ApplicationHandle,
		"sky://scm/updateGroup",
		json!({
			"groupHandle": &GroupHandle,
			"groupId": &GroupID,
			"providerId": &ProviderID,
			"resourceStates": &ResourceStates,
			"scmHandle": SCMHandle,
		}),
	);

	dev_log!(
		"grpc",
		"[SCMGroup] scm_handle={:?} group={} resources={}",
		SCMHandle,
		GroupID,
		ResourceStates.as_array().map(|States| States.len()).unwrap_or(0)
	);
}

use serde_json::{Value, json};

use super::Helper::{
	OptionalNumberField::Fn as OptionalNumberField,
	PersistGroupMarkers::Fn as PersistGroupMarkers,
	TextField::Fn as TextField,
};
use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

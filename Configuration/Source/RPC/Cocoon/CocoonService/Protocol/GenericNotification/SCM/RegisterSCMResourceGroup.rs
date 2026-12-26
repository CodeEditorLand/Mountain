//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SCM::RegisterSCMResourceGroup: `register_scm_resource_group`
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: reads `scmHandle` / `scm_handle` (default
//!   `0`), `groupHandle` / `group_handle`, `groupId` / `group_id` and `label`
//!   (falling back to the group id); returns without registering when the group
//!   id is empty. Otherwise awaits `UpdateSourceControlGroup` with an empty
//!   `resourceStates` list and emits `sky://scm/registerGroup` with
//!   `{groupHandle, groupId, label, scmHandle}`.
//! - `MUST` log and drop an empty group id before any side effect (mechanism:
//!   early return).
//!
//! ## Limits
//!
//! - Does not verify that the provider handle was previously registered; the
//!   environment decides what an unknown handle means.
//! - A `UpdateSourceControlGroup` failure is logged and does not stop the
//!   renderer emit.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is not returned to the caller.

/// Register an SCM resource group from legacy notification parameters.
pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let SCMHandle = OptionalNumberField(&Params, &["scmHandle", "scm_handle"])
		.unwrap_or(0) as u32;

	let GroupHandle = TextField(&Params, &["groupHandle", "group_handle"]);

	let GroupID = TextField(&Params, &["groupId", "group_id"]);

	let RawLabel = TextField(&Params, &["label"]);

	let Label = match RawLabel.is_empty() {
		true => GroupID.clone(),

		false => RawLabel,
	};

	if GroupID.is_empty() {
		dev_log!(
			"provider-register",
			"[ProviderRegister] scm-group skip: missing group_id"
		);

		return;
	}

	let GroupData = json!({
		"groupId": &GroupID,
		"label": &Label,
		"providerHandle": SCMHandle,
		"resourceStates": [],
	});

	if let Err(Error) =
		Environment.UpdateSourceControlGroup(SCMHandle, GroupData).await
	{
		dev_log!(
			"cocoon",
			"warn: [CocoonService] register_scm_resource_group failed: {}",
			Error
		);
	}

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Environment.ApplicationHandle,
		"sky://scm/registerGroup",
		json!({
			"groupHandle": &GroupHandle,
			"groupId": &GroupID,
			"label": &Label,
			"scmHandle": SCMHandle,
		}),
	);

	dev_log!(
		"grpc",
		"[SCM] register group scm_handle={} group_id={} label={}",
		SCMHandle,
		GroupID,
		Label
	);
}

use Common::SourceControlManagement::Provider::Trait as _;
use serde_json::{Value, json};

use super::Helper::{
	OptionalNumberField::Fn as OptionalNumberField,
	TextField::Fn as TextField,
};
use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

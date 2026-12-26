//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SCM::RegisterSCMProvider: `register_scm_provider`
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: reads `id` / `scmId` / `scm_id`; returns
//!   without any side effect when it is empty. Otherwise resolves the handle
//!   from `handle` / `scmHandle` / `scm_handle` or the `SCMID`-derived hash,
//!   stores the provider metadata in `Markers`, awaits `CreateSourceControl`,
//!   and emits `sky://scm/register` with `{extensionId, handle, label, rootUri,
//!   scmId}`.
//! - `MUST` preserve a wire handle verbatim (mechanism:
//!   `Option::unwrap_or_else`).
//!
//! ## Limits
//!
//! - Best-effort: a `CreateSourceControl` failure is logged and does not stop
//!   the renderer emit.
//! - `rootUri` falls back to `file:///` when the value cannot be converted.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is not returned to the caller.

/// Register an SCM provider from legacy notification parameters.
pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let SCMID = TextField(&Params, &["id", "scmId", "scm_id"]);

	if SCMID.is_empty() {
		dev_log!(
			"provider-register",
			"[ProviderRegister] scm skip: missing scm_id"
		);

		return;
	}

	let RawLabel = TextField(&Params, &["label"]);

	let Label = match RawLabel.is_empty() {
		true => SCMID.clone(),

		false => RawLabel,
	};

	let ExtensionID = TextField(&Params, &["extensionId", "extension_id"]);

	let RootURI = Params
		.get("rootUri")
		.or_else(|| Params.get("root_uri"))
		.cloned()
		.unwrap_or(Value::Null);

	let RootURIString = ResolveRootURI(&RootURI);

	let Handle =
		OptionalNumberField(&Params, &["handle", "scmHandle", "scm_handle"])
			.map(|Handle| Handle as u32)
			.unwrap_or_else(|| HandleFor(&SCMID));

	let ProviderDTO = Provider::Struct {
		AcceptInputCommand:None,

		CommitTemplate:None,

		Count:None,

		Handle,

		Identifier:SCMID.clone(),

		InputBox:None,

		Label:Label.clone(),

		RootURI:None,
	};

	#[cfg(not(feature = "ReactorDiagnostics"))]
	let _ = Environment
		.ApplicationState
		.Feature
		.Markers
		.SourceControlManagementProviders
		.insert(u64::from(Handle), ProviderDTO);

	#[cfg(feature = "ReactorDiagnostics")]
	Environment
		.ApplicationState
		.Feature
		.Markers
		.Handle
		.InsertProvider(u64::from(Handle), ProviderDTO)
		.await;

	if let Err(Error) = Environment
		.CreateSourceControl(json!({
			"handle": Handle,
			"id": &SCMID,
			"label": &Label,
			"rootUri": &RootURIString,
		}))
		.await
	{
		dev_log!(
			"cocoon",
			"warn: [CocoonService] register_scm_provider CreateSourceControl \
			 failed: {}",
			Error
		);
	}

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Environment.ApplicationHandle,
		"sky://scm/register",
		json!({
			"extensionId": &ExtensionID,
			"handle": Handle,
			"label": &Label,
			"rootUri": &RootURIString,
			"scmId": &SCMID,
		}),
	);

	dev_log!(
		"grpc",
		"[SCM] register provider scmId={} label={} ext={} handle={}",
		SCMID,
		Label,
		ExtensionID,
		Handle
	);
}

use Common::SourceControlManagement::{DTO::Provider, Provider::Trait as _};
use serde_json::{Value, json};

use super::Helper::{
	HandleFor::Fn as HandleFor,
	OptionalNumberField::Fn as OptionalNumberField,
	ResolveRootURI::Fn as ResolveRootURI,
	TextField::Fn as TextField,
};
use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

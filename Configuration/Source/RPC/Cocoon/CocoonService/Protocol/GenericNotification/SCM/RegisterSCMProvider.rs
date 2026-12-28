//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SCM::RegisterSCMProvider: `register_scm_provider`
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: reads `id` / `scmID` / `scm_id`; returns
//!   without any side effect when it is empty. Otherwise resolves the handle
//!   from `handle` / `scmHandle` / `scm_handle` or the `SCMID`-derived hash,
//!   carries the optional `parentHandle`, `iconPath` and `inputBoxDocumentUri`
//!   (`inputBoxDocumentURI` alias) fields, stores the provider metadata in
//!   `Markers`, awaits `CreateSourceControl`, and emits `sky://scm/register`
//!   with `{extensionId, handle, iconPath, inputBoxDocumentUri, label,
//!   parentHandle, rootUri, scmID}`.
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
	let SCMID = TextField(&Params, &["id", "scmID", "scmId", "scm_id"]);

	if SCMID.is_empty() {
		Hosted::Diagnostic_Log!(
			Hosted::Diagnostic::Code::MountainSCMRegisterSkipped,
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

	let IconPath = Params.get("iconPath").cloned();

	let InputBoxDocumentURI = Params
		.get("inputBoxDocumentUri")
		.or_else(|| Params.get("inputBoxDocumentURI"))
		.cloned();

	let Handle =
		OptionalNumberField(&Params, &["handle", "scmHandle", "scm_handle"])
			.map(|Handle| Handle as u32)
			.unwrap_or_else(|| HandleFor(&SCMID));

	let ParentHandle =
		OptionalNumberField(&Params, &["parentHandle", "parent_handle"])
			.map(|Handle| Handle as u32);

	let ProviderDTO = Provider::Struct {
		AcceptInputCommand:None,

		CommitTemplate:None,

		Count:None,

		Handle,

		IconPath:IconPath.clone(),

		Identifier:SCMID.clone(),

		InputBox:None,

		InputBoxDocumentURI:InputBoxDocumentURI.clone(),

		Label:Label.clone(),

		ParentHandle,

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

	M!(Environment
	.CreateSourceControl(json!({
		"handle": Handle,
		"id": &SCMID,
		"iconPath": &IconPath,
		"inputBoxDocumentUri": &InputBoxDocumentURI,
		"label": &Label,
		"parentHandle": ParentHandle,
		"rootUri": &RootURIString,
	}))
	.await |> Best_Effort(|Error| Hosted::Diagnostic_Log!(
		Hosted::Diagnostic::Code::MountainSCMCreateSourceControlFailed,

		"[CocoonService] register_scm_provider CreateSourceControl failed: {}",

		Error;

		"error" => Error,

		"scmID" => &SCMID
	)));

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Environment.ApplicationHandle,
		"sky://scm/register",
		json!({
			"extensionId": &ExtensionID,
			"handle": Handle,
			"iconPath": &IconPath,
			"inputBoxDocumentUri": &InputBoxDocumentURI,
			"label": &Label,
			"parentHandle": ParentHandle,
			"rootUri": &RootURIString,
			"scmID": &SCMID,
		}),
	);

	Hosted::Diagnostic_Verbose!(
		Hosted::Diagnostic::Code::MountainSCMProviderRegistered,
		"[SCM] register provider scmID={} label={} ext={} handle={}",
		SCMID,
		Label,
		ExtensionID,
		Handle;
		"extension" => &ExtensionID,
		"handle" => Handle,
		"label" => &Label,
		"scmID" => &SCMID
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
use crate::Environment::MountainEnvironment::MountainEnvironment;

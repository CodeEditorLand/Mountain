//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SCM::UnregisterSCMProvider: `unregister_scm_provider`
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: reads `scmID` / `scm_id` and the explicit
//!   `handle`; skips when both are absent. Otherwise resolves the handle (the
//!   explicit value or the `SCMID`-derived hash), removes the provider
//!   registration, disposes the SCM provider state, emits
//!   `sky://scm/unregister` with `{ scmID }` and logs.
//! - `MUST` skip a missing handle and empty `scmID` without unregistering or
//!   emitting (mechanism: `if SCMID.is_empty() && DirectHandle.is_none()`).
//!
//! ## Limits
//!
//! - Does not verify that the handle names an SCM provider; an explicit handle
//!   is accepted even when `scmID` is empty, and the event carries an empty
//!   `scmID`.
//! - A `DisposeSourceControl` failure is logged and the renderer event still
//!   fires.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is not returned to the caller.

/// Unregister an SCM provider from legacy notification parameters.
pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let SCMID = TextField(&Params, &["scmID", "scmId", "scm_id"]);

	let DirectHandle =
		OptionalNumberField(&Params, &["handle"]).map(|Handle| Handle as u32);

	if SCMID.is_empty() && DirectHandle.is_none() {
		Hosted::Diagnostic_Log!(
			Hosted::Diagnostic::Code::MountainSCMUnregisterSkipped,
			"[ProviderUnregister] scm skip: missing handle / scmID"
		);

		return;
	}

	let Handle = DirectHandle.unwrap_or_else(|| HandleFor(&SCMID));

	#[cfg(not(feature = "ReactorExtensionState"))]
	Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.UnregisterProvider(Handle);

	#[cfg(feature = "ReactorExtensionState")]
	Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.UnregisterProvider(Handle)
		.await;

	M!(Environment.DisposeSourceControl(Handle).await |> Best_Effort(|Error| Hosted::Diagnostic_Log!(
		Hosted::Diagnostic::Code::MountainSCMDisposeFailed,

		"[ProviderUnregister] scm DisposeSourceControl failed for handle {}: {:?}",
		Handle,

		Error;

		"error" => format!("{:?}", Error),

		"handle" => Handle,

		"scmID" => &SCMID
	)));

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Environment.ApplicationHandle,
		"sky://scm/unregister",
		json!({ "scmID": SCMID }),
	);

	Hosted::Diagnostic_Verbose!(
		Hosted::Diagnostic::Code::MountainSCMProviderUnregistered,
		"[ProviderUnregister] scm scm_id={} handle={}",
		SCMID,
		Handle;
		"handle" => Handle,
		"scmID" => &SCMID
	);
}

use Common::SourceControlManagement::Provider::Trait as _;
use serde_json::{Value, json};

use super::Helper::{
	HandleFor::Fn as HandleFor,
	OptionalNumberField::Fn as OptionalNumberField,
	TextField::Fn as TextField,
};
use crate::Environment::MountainEnvironment::MountainEnvironment;

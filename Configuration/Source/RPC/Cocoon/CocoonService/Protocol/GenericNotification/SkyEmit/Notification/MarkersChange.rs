//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::MarkersChange: update diagnostics
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: reads `owner` (default `"unknown"`) and
//!   `entries` (default `[]`) and applies them through
//!   `Diagnostic::Manager::DiagnosticManager::SetDiagnostics`; the provider
//!   emits `sky://diagnostics/changed` with the changed URI set.
//! - `MUST` run the async provider call on the Tauri runtime so the
//!   fire-and-forget handler returns immediately (mechanism:
//!   `tauri::async_runtime::spawn`).
//!
//! ## Limits
//!
//! - Does not propagate provider failures: the spawned task logs them at warn.
//! - A missing or non-array `entries` is forwarded and rejected by the provider
//!   (the renderer receives no diagnostics for that call).

/// Apply one `markers.change` payload to the diagnostics provider.
pub fn Fn(Params: Value, Environment: &MountainEnvironment) {
	let Owner = M!(Params |> Key("owner") |> Texted |> Or("unknown") |> Genic);

	let Entries =
		M!(Params |> Key("entries") |> Clone |> Or(serde_json::json!([])));

	let Environment = Environment.clone();

	Hosted::Execution::Spawn::Tauri(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			M!(Environment.SetDiagnostics(Owner, Entries).await |> Best_Effort(|Error| dev_log!(
				"cocoon",

				"warn: [CocoonService] markers.change SetDiagnostics failed: \
				 {:?}",
				Error
			)));

			use Common::{
				Diagnostic,
				Diagnostic::Manager::DiagnosticManager as _,
			};
		},
	);
}

use serde_json::Value;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

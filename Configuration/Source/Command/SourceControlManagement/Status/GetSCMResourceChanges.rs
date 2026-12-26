//! # LibraryMountain::Command::SourceControlManagement::Status::GetSCMResourceChanges: provider resources
//!
//! ## Contract
//!
//! - `GetSCMResourceChanges(State, ProviderIdentifier) -> Result<Value,
//!   String>`: scans `SourceControlManagementResources` across groups and
//!   returns `{ resources: [...] }` with every resource whose `ProviderHandle`
//!   equals the parsed identifier.
//! - `MUST` parse `ProviderIdentifier` as `u32`, defaulting to `0` on failure.
//! - Never returns `Err` (mechanism: the scan result is discarded with `let
//!   _`).
//!
//! ## Limits
//!
//! - A non-numeric identifier is treated as handle `0`; a provider whose handle
//!   is `0` may then match.
//! - No matches yields an empty `resources` array.
//! - Does not read provider or group tables; only the resources table.

#[command]
/// Returns every resource whose `ProviderHandle` matches
/// `ProviderIdentifier`; never returns `Err`.
pub async fn GetSCMResourceChanges(
	State:State<'_, Arc<ApplicationState>>,

	ProviderIdentifier:String,
) -> Result<Value, String> {

	dev_log!(
		"commands",

		"getting resource changes for provider: {}",

		ProviderIdentifier
	);

	let provider_handle_u32 = ProviderIdentifier.parse::<u32>().unwrap_or(0);

	let mut ProviderResources = Vec::new();

	#[cfg(not(feature = "ReactorDiagnostics"))]
	let _ = State
		.Feature
		.Markers
		.SourceControlManagementResources
		.scan::<u64, ()>(.., |_, group_resources| {
			for vec_resources in group_resources.values() {
				for r in vec_resources {
					if r.ProviderHandle == provider_handle_u32 {
						ProviderResources.push(r.clone());
					}
				}
			}

			std::ops::ControlFlow::Continue(())
		});

	#[cfg(feature = "ReactorDiagnostics")]
	State.Feature.Markers.Handle.Resources(|Resources| {
		for group_resources in Resources.values() {
			for vec_resources in group_resources.values() {
				for r in vec_resources {
					if r.ProviderHandle == provider_handle_u32 {
						ProviderResources.push(r.clone());
					}
				}
			}
		}
	});

	Ok(json!({ "resources": ProviderResources }))
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{State, command};

use crate::{
	ApplicationState::State::ApplicationState::Struct as ApplicationState,
	dev_log,
};

//! # Mountain::Command::SourceControlManagement::GetSCMResourceChanges
//!
//! ## What this is
//!
//! Tauri command `GetSCMResourceChanges`: lists resources for a given SCM
//! provider by flattening the `SourceControlManagementResources` table across
//! groups and filtering `ProviderHandle == ProviderIdentifier`.
//!
//! ## What it refuses
//!
//! - A non-numeric identifier: parses as handle `0`; no matches yields an empty
//!   `resources` array.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{State, command};

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	dev_log,
};

#[command]
/// Gets s c m resource changes.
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

	Ok(json!({ "resources": ProviderResources }))
}

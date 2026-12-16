//! Tauri command - list resources for a given SCM provider. The
//! resources map is keyed by `(group_id, ...)`; we flatten across
//! groups and filter by `ProviderHandle == ProviderIdentifier`.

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
		.scan::<u32, ()>(.., |_, group_resources| {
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

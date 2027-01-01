//! # LibraryMountain::Command::SourceControlManagement::Status::GetSCMResourceChanges: provider resources
//!
//! ## Contract
//!
//! - `GetSCMResourceChanges(State, ProviderIdentifier) -> Result<Value,
//!   String>`: returns `{ resources: [...] }`. The stock renderer
//!   `MainThreadSCM` owns provider resources, so Mountain keeps no mirror and
//!   the array is empty.
//! - Never returns `Err`.
//!
//! ## Limits
//!
//! - Always returns an empty `resources` array.

#[command]
/// Returns an empty resource list (the stock renderer owns SCM resources);
/// never returns `Err`.
pub async fn GetSCMResourceChanges(
	State:State<'_, Arc<ApplicationState>>,

	ProviderIdentifier:String,
) -> Result<Value, String> {

	dev_log!(
		"commands",

		"getting resource changes for provider: {}",

		ProviderIdentifier
	);

	let _ = State;

	Ok(json!({ "resources": [] }))
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{State, command};

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	dev_log,
};

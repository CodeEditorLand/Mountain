//! # LibraryMountain::Command::SourceControlManagement::Status::GetAllSourceControlManagementState: SCM snapshot
//!
//! ## Contract
//!
//! - `GetAllSourceControlManagementState(State) -> Result<Value, String>`:
//!   returns the Mountain-side SCM marker snapshot as `{ groups, providers,
//!   resources }`.
//! - `MUST` return all three keys as JSON objects. The stock renderer
//!   `MainThreadSCM` owns providers, groups and resources, so Mountain keeps no
//!   mirror and every map is empty.
//! - Never returns `Err`.
//!
//! ## Limits
//!
//! - Empty maps always.

#[command]
/// Returns the empty Mountain-side SCM snapshot (`{ groups, providers,
/// resources }`); the stock renderer owns SCM state. Never returns `Err`.
pub async fn GetAllSourceControlManagementState(
	State:State<'_, Arc<ApplicationState>>,
) -> Result<Value, String> {

	dev_log!("commands", "getting all SCM state for UI");

	let _ = State;

	Ok(json!({
		"groups": {},
		"providers": {},
		"resources": {},
	}))
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{State, command};

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	dev_log,
};

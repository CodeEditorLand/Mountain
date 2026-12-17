//! # Mountain::Command::SourceControlManagement::GetAllSourceControlManagementState
//!
//! ## What this is
//!
//! Tauri command `GetAllSourceControlManagementState`: full snapshot of every
//! registered SCM provider, its resource groups and resources (from the
//! `Markers` tables) as `{providers, groups, resources}`, driving the SCM
//! viewlet's first paint.
//!
//! ## What it refuses
//!
//! - Nothing at this level: empty tables yield empty maps.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{State, command};

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	dev_log,
};

#[command]
/// Gets all source control management state.
pub async fn GetAllSourceControlManagementState(
	State:State<'_, Arc<ApplicationState>>,
) -> Result<Value, String> {
	dev_log!("commands", "getting all SCM state for UI");

	let Providers = State
		.Feature
		.Markers
		.SourceControlManagementProviders
		.range_cloned::<u64, _>(..)
		.collect::<std::collections::HashMap<_, _>>();

	let Groups = State
		.Feature
		.Markers
		.SourceControlManagementGroups
		.range_cloned::<u64, _>(..)
		.collect::<std::collections::HashMap<_, _>>();

	let Resources = State
		.Feature
		.Markers
		.SourceControlManagementResources
		.range_cloned::<u64, _>(..)
		.collect::<std::collections::HashMap<_, _>>();

	Ok(json!({
		"providers": Providers,
		"groups": Groups,
		"resources": Resources,
	}))
}

//! # LibraryMountain::Command::SourceControlManagement::Status::GetAllSourceControlManagementState: SCM snapshot
//!
//! ## Contract
//!
//! - `GetAllSourceControlManagementState(State) -> Result<Value, String>`:
//!   reads the `SourceControlManagementProviders`,
//!   `SourceControlManagementGroups` and `SourceControlManagementResources`
//!   marker tables into maps and returns `{ groups, providers, resources }`.
//! - `MUST` return all three keys as JSON objects keyed by marker key.
//! - Never returns `Err` (mechanism: infallible `range_cloned` collection).
//!
//! ## Limits
//!
//! - Does not filter by provider or workspace; returns every row in the three
//!   tables.
//! - Empty tables yield empty maps.

#[command]
/// Returns every SCM provider, group and resource row from the marker tables;
/// never returns `Err`.
pub async fn GetAllSourceControlManagementState(
	State:State<'_, Arc<ApplicationState>>,
) -> Result<Value, String> {

	dev_log!("commands", "getting all SCM state for UI");

	#[cfg(not(feature = "ReactorDiagnostics"))]
	let Providers = State
		.Feature
		.Markers
		.SourceControlManagementProviders
		.range_cloned::<u64, _>(..)
		.collect::<std::collections::HashMap<_, _>>();

	#[cfg(not(feature = "ReactorDiagnostics"))]
	let Groups = State
		.Feature
		.Markers
		.SourceControlManagementGroups
		.range_cloned::<u64, _>(..)
		.collect::<std::collections::HashMap<_, _>>();

	#[cfg(not(feature = "ReactorDiagnostics"))]
	let Resources = State
		.Feature
		.Markers
		.SourceControlManagementResources
		.range_cloned::<u64, _>(..)
		.collect::<std::collections::HashMap<_, _>>();

	#[cfg(feature = "ReactorDiagnostics")]
	let Providers = State.Feature.Markers.Handle.Providers(|Providers| {
		Providers
			.iter()
			.map(|(Handle, Provider)| (*Handle, (**Provider).clone()))
			.collect::<std::collections::HashMap<_, _>>()
	});

	#[cfg(feature = "ReactorDiagnostics")]
	let Groups = State.Feature.Markers.Handle.Groups(|Groups| {
		Groups
			.iter()
			.map(|(Handle, Groups)| (*Handle, (**Groups).clone()))
			.collect::<std::collections::HashMap<_, _>>()
	});

	#[cfg(feature = "ReactorDiagnostics")]
	let Resources = State.Feature.Markers.Handle.Resources(|Resources| {
		Resources
			.iter()
			.map(|(Handle, Groups)| (*Handle, (**Groups).clone()))
			.collect::<std::collections::HashMap<_, _>>()
	});

	Ok(json!({
		"groups": Groups,
		"providers": Providers,
		"resources": Resources,
	}))
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{State, command};

use crate::{
	ApplicationState::State::ApplicationState::Struct as ApplicationState,
	dev_log,
};

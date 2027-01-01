//! # LibraryMountain::Environment::Interface::TreeViewProvider::Registration::RegisterTreeDataProvider: provider registration
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <ViewIdentifier>, <Options>) -> Result<(),
//!   Error_Common::Enum>`: deserialises `Options` into
//!   `Common::TreeView::DTO::Options::DTOOptionsRow`, inserts a
//!   `TreeViewStateDTO` into `ActiveTreeViews` under `<ViewIdentifier>` with
//!   `SideCarIdentifier = "cocoon-main"`, and emits `TreeViewCreate` with
//!   `{options, viewId}`.
//! - `MUST` overwrite any existing `ActiveTreeViews` entry for the same view.
//! - Refuses invalid options with `Error_Common::Enum::InvalidArgument {
//!   ArgumentName: "Options" }` (mechanism: `serde_json::from_value` `Result`),
//!   and an emit failure with `Error_Common::Enum::UserInterfaceInteraction`
//!   (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Does not validate options beyond deserialising `Options::DTOOptionsRow`.
//! - Hard-codes the sidecar identifier to `cocoon-main`.

/// Registers a new tree data provider.
///
/// # Errors
///
/// Returns `Error_Common::Enum::InvalidArgument` for unparseable options and
/// `Error_Common::Enum::UserInterfaceInteraction` when the emit fails.
pub(crate) async fn Fn(
	env: &crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier: String,

	options: serde_json::Value,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Registering data provider for view: {}",
		view_identifier
	);

	let options_dto: DTOOptionsRow = serde_json::from_value(options.clone())
		.map_err(|error| {
			Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "Options".into(),
				Reason: error.to_string(),
			}
		})?;

	// For now, assume all extension providers come from the main sidecar.

	let new_state = TreeViewStateDTO {
		Badge: None,

		CanSelectMany: options_dto.CanSelectMany,

		CheckboxStates: std::sync::Arc::new(bbtree::BBTreeMap::new()),

		Description: None,

		ExpandedNodes: std::sync::Arc::new(bbtree::BBTreeMap::new()),

		HasHandleDrag: options_dto.HasHandleDrag,

		HasHandleDrop: options_dto.HasHandleDrop,

		HasResolve: false,

		IsVisible: false,

		Message: None,

		Provider: None,

		SelectedHandles: std::sync::Arc::new(Vec::new()),

		SideCarIdentifier: Some("cocoon-main".to_string()),

		Title: None,

		ViewIdentifier: view_identifier.clone(),
	};

	#[cfg(not(feature = "ReactorSurfaceState"))]
	{
		let _ = env
			.ApplicationState
			.Feature
			.TreeViews
			.ActiveTreeViews
			.insert(view_identifier.clone(), new_state);
	}

	#[cfg(feature = "ReactorSurfaceState")]
	{
		env.ApplicationState
			.Feature
			.TreeViews
			.AddOrUpdate(view_identifier.clone(), new_state)
			.await;
	}

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewCreate.AsStr(),
			json!({ "options": options, "viewId": view_identifier }),
		)
		.map_err(|Error| {
			Error_Common::ErrorCommon::UserInterfaceInteraction {
				Reason: Error.to_string(),
			}
		})?;

	Ok(())
}

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	TreeView::DTO::Options::DTOOptionsRow,
};
use serde_json::json;
use tauri::Emitter;

use crate::{
	ApplicationState::DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO as TreeViewStateDTO,
	dev_log,
};

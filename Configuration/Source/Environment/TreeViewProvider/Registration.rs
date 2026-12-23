//! # LibraryMountain::Environment::TreeViewProvider::Registration: tree-view provider registration
//!
//! ## Contract
//!
//! - `RegisterTreeDataProvider(<Environment>, <ViewIdentifier>, <Options>) ->
//!   Result<(), Error_Common::Enum>`: deserialises `Options` into
//!   `Common::TreeView::DTO::Options::Struct`, inserts a `TreeViewStateDTO`
//!   into `ActiveTreeViews` under `<ViewIdentifier>` with `SideCarIdentifier =
//!   "cocoon-main"`, and emits `TreeViewCreate` with `{options, viewId}`.
//! - `UnregisterTreeDataProvider(<Environment>, <ViewIdentifier>) -> Result<(),
//!   Error_Common::Enum>`: removes the view from `ActiveTreeViews` and emits
//!   `TreeViewDispose` with `{viewId}`.
//! - `MUST` overwrite any existing `ActiveTreeViews` entry for the same view.
//! - Refuses invalid options with `Error_Common::Enum::InvalidArgument {
//!   ArgumentName: "Options" }` (mechanism: `serde_json::from_value` `Result`),
//!   and an emit failure with `Error_Common::Enum::UserInterfaceInteraction`
//!   (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Does not validate options beyond deserialising `Options::Struct`.
//! - Hard-codes the sidecar identifier to `cocoon-main`.
//! - Does not verify that a view exists on unregistration; the removal result
//!   is ignored and `TreeViewDispose` is emitted regardless.

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	TreeView::DTO::Options::Struct,
};
use serde_json::json;
use tauri::Emitter;

use crate::{
	ApplicationState::DTO::TreeViewStateDTO::TreeViewStateDTO,
	Environment::Utility,
	dev_log,
};

/// Registers a new tree data provider.
///
/// # Errors
///
/// Returns `Error_Common::Enum::InvalidArgument` for unparseable options and
/// `Error_Common::Enum::UserInterfaceInteraction` when the emit fails.
pub(super) async fn RegisterTreeDataProvider(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	options:serde_json::Value,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Registering data provider for view: {}",
		view_identifier
	);

	let options_dto:Struct =
		serde_json::from_value(options.clone()).map_err(|error| {
			Error_Common::Enum::InvalidArgument {
				ArgumentName:"Options".into(),
				Reason:error.to_string(),
			}
		})?;

	// For now, assume all extension providers come from the main sidecar.

	let new_state = TreeViewStateDTO {
		Badge:None,

		CanSelectMany:options_dto.CanSelectMany,

		CheckboxStates:std::sync::Arc::new(bbtree::BBTreeMap::new()),

		Description:None,

		HasHandleDrag:options_dto.HasHandleDrag,

		HasHandleDrop:options_dto.HasHandleDrop,

		HasResolve:false,

		IsVisible:false,

		Message:None,

		Provider:None,

		SideCarIdentifier:Some("cocoon-main".to_string()),

		Title:None,

		ViewIdentifier:view_identifier.clone(),
	};

	let _ = env
		.ApplicationState
		.Feature
		.TreeViews
		.ActiveTreeViews
		.insert(view_identifier.clone(), new_state);

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewCreate.AsStr(),
			json!({ "options": options, "viewId": view_identifier }),
		)
		.map_err(|Error| {
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:Error.to_string(),
			}
		})?;

	Ok(())
}

/// Unregisters a tree data provider.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails.
pub(super) async fn UnregisterTreeDataProvider(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Unregistering data provider for view: {}",
		view_identifier
	);

	env.ApplicationState
		.Feature
		.TreeViews
		.ActiveTreeViews
		.remove(&view_identifier);

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewDispose.AsStr(),
			json!({ "viewId": view_identifier }),
		)
		.map_err(|Error| {
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:Error.to_string(),
			}
		})
}

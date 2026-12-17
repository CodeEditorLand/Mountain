//! # Mountain::Environment::TreeViewProvider::Registration
//!
//! ## What this is
//!
//! Tree-view provider registration and unregistration:
//! `register_tree_data_provider` deserialises `Options`, inserts a
//! `TreeViewStateDTO` into `ActiveTreeViews` and emits `TreeViewCreate`;
//! `unregister_tree_data_provider` removes it and emits `TreeViewDispose`.
//!
//! ## What it refuses
//!
//! - Invalid options: `InvalidArgument`; emit failures:
//!   `UserInterfaceInteraction`.

use CommonLibrary::{
	Error::Common,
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
pub(super) async fn register_tree_data_provider(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	options:serde_json::Value,
) -> Result<(), Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Registering data provider for view: {}",
		view_identifier
	);

	let options_dto:Struct =
		serde_json::from_value(options.clone()).map_err(|error| {
			Common::Enum::InvalidArgument {
				ArgumentName:"Options".into(),
				Reason:error.to_string(),
			}
		})?;

	// For now, assume all extension providers come from the main sidecar.
	let side_car_identifier = "cocoon-main".to_string();

	let new_state = TreeViewStateDTO {
		ViewIdentifier:view_identifier.clone(),

		Provider:None,

		SideCarIdentifier:Some(side_car_identifier),

		IsVisible:false,

		CanSelectMany:options_dto.CanSelectMany,

		HasHandleDrag:options_dto.HasHandleDrag,

		HasHandleDrop:options_dto.HasHandleDrop,

		Message:None,

		Title:None,

		Description:None,

		Badge:None,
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
			json!({ "viewId": view_identifier, "options": options }),
		)
		.map_err(|Error| {
			Common::Enum::UserInterfaceInteraction { Reason:Error.to_string() }
		})?;

	Ok(())
}

/// Unregisters a tree data provider.
pub(super) async fn unregister_tree_data_provider(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,
) -> Result<(), Common::Enum> {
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
			Common::Enum::UserInterfaceInteraction { Reason:Error.to_string() }
		})
}

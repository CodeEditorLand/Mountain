//! # LibraryMountain::Environment::Interface::TreeViewProvider::UIState::SetTreeViewMessage: tree-view message update
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <ViewIdentifier>, <Message>) -> Result<(),
//!   Error_Common::Enum>`: updates `ActiveTreeViews` `Message` and emits
//!   `TreeViewSetMessage` with `{message, viewId}`.
//! - Refuses an unknown view with `Error_Common::Enum::TreeViewProviderNotFound`
//!   (matching upstream `$setMessage` throwing `NoTreeViewError`) and an emit
//!   failure with `Error_Common::Enum::UserInterfaceInteraction` (mechanism:
//!   `map_err`).
//!
//! ## Limits
//!
//! - Does not create a view; the existence check precedes the state update and
//!   the event emit.

/// Updates the tree view message displayed in the UI.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails.
pub(crate) async fn Fn(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	message:Option<String>,
) -> Result<(), Error_Common::ErrorCommon> {

	dev_log!(
		"extensions",

		"[TreeViewProvider] Setting message for view '{}': {:?}",

		view_identifier,

		message
	);

	if !env.ApplicationState.Feature.TreeViews.Contains(&view_identifier) {
		return Err(Error_Common::ErrorCommon::TreeViewProviderNotFound {
			ViewIdentifier:view_identifier,
		});
	}

	#[cfg(not(feature = "ReactorSurfaceState"))]
	env.ApplicationState.Feature.TreeViews.ActiveTreeViews.update(
		&view_identifier,

		|_, view_state| {
			view_state.Message = message.clone();
		},
	);

	#[cfg(feature = "ReactorSurfaceState")]
	{
		let MessageForUpdate = message.clone();

		env.ApplicationState
			.Feature
			.TreeViews
			.Update(&view_identifier, move |_, view_state| {
				view_state.Message = MessageForUpdate;
			})
			.await;
	}

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewSetMessage.AsStr(),

			json!({ "message": message, "viewId": view_identifier }),
		)
		.map_err(|Error| {
			Error_Common::ErrorCommon::UserInterfaceInteraction {
				Reason:format!("Failed to emit tree view message: {}", Error),
			}
		})
}

use Common::{Error::Common as Error_Common, IPC::SkyEvent};

use serde_json::json;

use tauri::Emitter;

use crate::dev_log;

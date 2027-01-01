//! # LibraryMountain::Environment::Interface::TreeViewProvider::UIState::SetTreeViewTitle: tree-view title update
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <ViewIdentifier>, <Title>, <Description>) -> Result<(),
//!   Error_Common::Enum>`: updates `Title` and `Description` and emits
//!   `TreeViewSetTitle` with `{description, title, viewId}`.
//! - Refuses an unknown view with `Error_Common::Enum::TreeViewProviderNotFound`
//!   (matching upstream `$setTitle` throwing `NoTreeViewError`) and an emit
//!   failure with `Error_Common::Enum::UserInterfaceInteraction` (mechanism:
//!   `map_err`).
//!
//! ## Limits
//!
//! - Does not create a view; the existence check precedes the state update and
//!   the event emit.

/// Updates the tree view's title and description.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails.
pub(crate) async fn Fn(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	title:Option<String>,

	description:Option<String>,
) -> Result<(), Error_Common::ErrorCommon> {

	dev_log!(
		"extensions",

		"[TreeViewProvider] Setting title/description for view '{}': {:?} {:?}",

		view_identifier,

		title,

		description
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
			view_state.Title = title.clone();

			view_state.Description = description.clone();
		},
	);

	#[cfg(feature = "ReactorSurfaceState")]
	{
		let TitleForUpdate = title.clone();

		let DescriptionForUpdate = description.clone();

		env.ApplicationState
			.Feature
			.TreeViews
			.Update(&view_identifier, move |_, view_state| {
				view_state.Title = TitleForUpdate;

				view_state.Description = DescriptionForUpdate;
			})
			.await;
	}

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewSetTitle.AsStr(),

			json!({
				"description": description,
				"title": title,
				"viewId": view_identifier,
			}),
		)
		.map_err(|Error| {
			Error_Common::ErrorCommon::UserInterfaceInteraction {
				Reason:format!("Failed to emit tree view title: {}", Error),
			}
		})
}

use Common::{Error::Common as Error_Common, IPC::SkyEvent};

use serde_json::json;

use tauri::Emitter;

use crate::dev_log;

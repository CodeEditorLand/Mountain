//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::PersistRecentlyOpened: PersistRecentlyOpened
//!
//! Delegates to the one `RecentlyOpened::Mutate` owner (shared
//! `Hosted::Persistence` store, schema `recently-opened`) so workspace-change
//! persistence and the `utilities:recentlyOpened:mutate` handler share one
//! record, lock and atomic writer.

/// Appends every folder in `Added` to
/// `<FiddeeRoot>/workspaces/RecentlyOpened.json`, deduping by URI and capping
/// at 50 entries (the VS Code default). Swallows every error - a failed write
/// must not prevent the workspace change.
pub(crate) fn Fn(Added: &[WorkSpaceFolderStateDTO]) {
	if Added.is_empty() {
		return;
	}

	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::RecentlyOpened::Mutate::Fn(
		|Current| {
			let mut Workspaces:Vec<serde_json::Value> = Current
				.get("workspaces")
				.and_then(serde_json::Value::as_array)
				.cloned()
				.unwrap_or_default();

			for Folder in Added {
				let URI = Folder.URI.to_string();

				Workspaces.retain(|Entry| {
					Entry
						.get("uri")
						.and_then(serde_json::Value::as_str)
						.unwrap_or("")

						!= URI.as_str()
				});

				Workspaces.insert(
					0,

					serde_json::json!({
						"label": Folder.GetDisplayName(),
						"uri": URI,
					}),
				);
			}

			Workspaces.truncate(50);

			Current.insert(
				"workspaces".into(),

				serde_json::Value::Array(Workspaces),
			);
		},
	);
}

use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO;

//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::PersistRecentlyOpened: PersistRecentlyOpened

/// Append every folder in `Added` to
/// `~/.fiddee/workspaces/RecentlyOpened.json`, deduping by URI and capping at
/// 50 entries (the VS Code default). Swallows every error - a failed write
/// must not prevent the workspace change. The dotfile root is resolved
/// through the `FiddeeRoot` atom so a future rename touches a single file.
pub(crate) fn Fn(Added:&[WorkSpaceFolderStateDTO]) {
	match Added.is_empty() {
		true => return,

		false => {},
	}

	let Path = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
		.join("workspaces")
		.join("RecentlyOpened.json");

	let mut Current:serde_json::Map<String, serde_json::Value> = M!(std::fs::read_to_string(&Path)
		.ok()
		.and_then(|Contents| {
			serde_json::from_str::<serde_json::Value>(&Contents).ok()
		})
		.and_then(|V| V.as_object().cloned())
		|> Default);

	let mut Workspaces = M!(Current
		|> Key("workspaces")
		|> Listed
		|> Map(|A| A.clone())
		|> Default);

	for Folder in Added {
		let URI = Folder.URI.to_string();

		Workspaces
			.retain(|Entry| M!(Entry |> Key("uri") |> Texted |> Or("")) != URI);

		Workspaces.insert(
			0,
			serde_json::json!({
				"label": Folder.GetDisplayName(),
				"uri": URI,
			}),
		);
	}

	Workspaces.truncate(50);

	Current.insert("workspaces".into(), serde_json::Value::Array(Workspaces));

	match Current.contains_key("files") {
		true => {},

		false => {
			Current.insert("files".into(), serde_json::json!([]));
		},
	}

	match Path.parent() {
		Some(Parent) => {
			if let Err(Error) = std::fs::create_dir_all(Parent) {
				dev_log!(
					"workspace",
					"warn: [RecentlyOpened] create_dir_all failed for {}: {}",
					Parent.display(),
					Error
				);
			}
		},

		None => {},
	}

	match serde_json::to_vec_pretty(&serde_json::Value::Object(Current)) {
		Ok(Serialised) => {
			if let Err(Error) = std::fs::write(&Path, Serialised) {
				dev_log!(
					"workspace",
					"warn: [RecentlyOpened] write failed for {}: {}",
					Path.display(),
					Error
				);
			}
		},

		Err(Error) => {
			dev_log!(
				"workspace",
				"warn: [RecentlyOpened] serialize failed: {}",
				Error
			);
		},
	}
}

use Common::IPC::SkyEvent;
use serde_json::{Value, json};
use Vine::Client;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

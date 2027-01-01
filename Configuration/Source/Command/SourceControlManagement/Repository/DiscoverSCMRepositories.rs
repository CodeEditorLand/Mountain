//! # LibraryMountain::Command::SourceControlManagement::Repository::DiscoverSCMRepositories: repository discovery
//!
//! ## Contract
//!
//! - `DiscoverSCMRepositories(State) -> Result<Value, String>`: walks each
//!   workspace folder URI and its ancestors, collects every path with a `.git`
//!   entry into a `BBTreeSet`, and returns `{ repositories: [{ name, root }] }`
//!   sorted by root and de-duplicated.
//! - `MUST` skip workspace folder URIs that are not file paths (mechanism:
//!   `to_file_path` failure in `let ... else`).
//! - `MUST` return `{ repositories: [] }` when no workspace folder is open;
//!   never returns `Err`.
//!
//! ## Limits
//!
//! - Does not search descendants of workspace folders for repositories, only
//!   each folder and its ancestors.
//! - Does not validate that `.git` is a directory or readable file, only that
//!   the path exists.
//! - `name` is empty when the root has no file name.

#[command]
/// Discovers Git repository roots for the open workspace folders; never
/// returns `Err`.
pub async fn DiscoverSCMRepositories(
	State: State<'_, Arc<ApplicationState>>,
) -> Result<Value, String> {
	let Folders = State.Workspace.GetWorkSpaceFolders();

	let mut Roots: BBTreeSet<PathBuf> = BBTreeSet::new();

	for Folder in Folders {
		let Ok(Start) = Folder.URI.to_file_path() else {
			continue;
		};

		let mut At: Option<PathBuf> = Some(Start);

		while let Some(Current) = At {
			if Current.join(".git").exists() {
				Roots.insert(Current.clone());
			}

			At = Current.parent().map(PathBuf::from);
		}
	}

	let Repositories: Vec<Value> = Roots
		.into_iter()
		.map(|Root| {
			json!({
				"name": Root
				.file_name()
				.and_then(|Each| Each.to_str())
				.unwrap_or("")
				.to_string(),
				"root": Root.to_string_lossy(),
			})
		})
		.collect();

	dev_log!("commands", "discovered {} repositories", Repositories.len());

	Ok(json!({ "repositories": Repositories }))
}

use std::{path::PathBuf, sync::Arc};

use bbtree::unsync::BBTreeSet;
use serde_json::{Value, json};
use tauri::{State, command};

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	dev_log,
};

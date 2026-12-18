//! # Mountain::Command::SourceControlManagement::DiscoverSCMRepositories
//!
//! ## What this is
//!
//! Tauri command `DiscoverSCMRepositories`: finds the Git repositories under
//! the open workspace folders - each folder and every ancestor carrying a
//! `.git` entry (directory or worktree file) - and answers
//! `{ repositories: [{ root, name }] }`, de-duplicated by root.
//!
//! ## What it refuses
//!
//! - No open workspace folder: `{ repositories: [] }`, never an error - a
//!   window with no folder simply has no repositories.

use std::{
	collections::BTreeSet,
	path::PathBuf,
	sync::Arc,
};

use serde_json::{Value, json};
use tauri::{State, command};

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	dev_log,
};

#[command]
/// Discovers Git repositories under the open workspace folders.
pub async fn DiscoverSCMRepositories(
	State:State<'_, Arc<ApplicationState>>,
) -> Result<Value, String> {
	let Folders = State.Workspace.GetWorkSpaceFolders();

	let mut Roots:BTreeSet<PathBuf> = BTreeSet::new();

	for Folder in Folders {
		let Ok(Start) = Folder.URI.to_file_path() else {
			continue;
		};

		let mut At:Option<PathBuf> = Some(Start);

		while let Some(Current) = At {
			if Current.join(".git").exists() {
				Roots.insert(Current.clone());
			}

			At = Current.parent().map(PathBuf::from);
		}
	}

	let Repositories:Vec<Value> = Roots
		.into_iter()
		.map(|Root| {
			let Name = Root
				.file_name()
				.and_then(|Each| Each.to_str())
				.unwrap_or("")
				.to_string();

			json!({
				"root": Root.to_string_lossy(),
				"name": Name,
			})
		})
		.collect();

	dev_log!(
		"commands",
		"discovered {} repositories",
		Repositories.len()
	);

	Ok(json!({ "repositories": Repositories }))
}

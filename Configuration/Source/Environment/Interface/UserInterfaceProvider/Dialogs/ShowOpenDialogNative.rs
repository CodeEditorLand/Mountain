//! # LibraryMountain::Environment::Interface::UserInterfaceProvider::Dialogs::ShowOpenDialogNative: local `tauri-plugin-dialog` open picker used when the Sky dialog request fails

/// Local `tauri-plugin-dialog` open picker used when the Sky dialog request
/// fails.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	Options: Option<OpenDialog::DTOOpenDialog>,
) -> Result<Option<Vec<PathBuf>>, Error_Common::ErrorCommon> {
	let mut Builder = Environment.ApplicationHandle.dialog().file();

	let (CanSelectMany, CanSelectFolders, CanSelectFiles) = match Options {
		Some(ref opts) => {
			match &opts.Base.Title {
				Some(title) => {
					Builder = Builder.set_title(title);
				},

				None => {},
			}

			match &opts.Base.DefaultPath {
				Some(path_string) => {
					Builder = Builder.set_directory(PathBuf::from(path_string));
				},

				None => {},
			}

			match &opts.Base.FilterList {
				Some(filters) => {
					for filter in filters {
						let extensions: Vec<&str> = filter
							.ExtensionList
							.iter()
							.map(AsRef::as_ref)
							.collect();

						Builder = Builder.add_filter(&filter.Name, &extensions);
					}
				},

				None => {},
			}

			(
				opts.CanSelectMany.unwrap_or_else(|| {
					opts.Properties.as_ref().is_some_and(|List| {
						List.iter()
							.any(|Each| Each.as_str() == "multiSelections")
					})
				}),
				opts.CanSelectFolders.unwrap_or_else(|| {
					opts.Properties.as_ref().is_some_and(|List| {
						List.iter().any(|Each| Each.as_str() == "openDirectory")
					})
				}),
				opts.CanSelectFiles.unwrap_or_else(|| {
					!opts.Properties.as_ref().is_some_and(|List| {
						List.iter().any(|Each| Each.as_str() == "openDirectory")
					})
				}),
			)
		},

		None => (false, false, true),
	};

	let PickedPaths: Option<Vec<FilePath>> =
		Hosted::Execution::Spawn::Blocking(
			Hosted::Execution::Lane::ExecutionLane::Background,
			move || {
				if CanSelectFolders {
					if CanSelectMany {
						Builder.blocking_pick_folders()
					} else {
						Builder.blocking_pick_folder().map(|p| vec![p])
					}
				} else if CanSelectFiles {
					if CanSelectMany {
						Builder.blocking_pick_files()
					} else {
						Builder.blocking_pick_file().map(|p| vec![p])
					}
				} else {
					None
				}
			},
		)
		.await
		.await
		.map_err(|Error| {
			Error_Common::ErrorCommon::UserInterfaceInteraction {
				Reason: format!("Dialog task failed: {}", Error),
			}
		})?;

	let Some(Paths) = PickedPaths else {
		return Ok(None);
	};

	let mut Resolved = Vec::with_capacity(Paths.len());

	for Picked in Paths {
		match Picked.into_path() {
			Ok(Path) => Resolved.push(Path),

			Err(_) => {
				return Err(
					Error_Common::ErrorCommon::UserInterfaceInteraction {
						Reason: String::from(
							"Open dialog returned a non-path result",
						),
					},
				);
			},
		}
	}

	Ok(Some(Resolved))
}

use std::path::PathBuf;

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	UserInterface::{
		DTO::{
			InputBox,
			OpenDialog,
			QuickPick,
			QuickPickItem,
			SaveDialog,
			Severity,
		},
		Provider,
	},
};
use async_trait::async_trait;
use serde::Serialize;
use serde_json::{Value, json};
use tauri::Emitter;
use tauri_plugin_dialog::{DialogExt, FilePath};
use tokio::time::{Duration, timeout};

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::dev_log;

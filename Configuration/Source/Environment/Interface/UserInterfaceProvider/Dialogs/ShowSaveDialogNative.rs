//! # LibraryMountain::Environment::Interface::UserInterfaceProvider::Dialogs::ShowSaveDialogNative: local `tauri-plugin-dialog` save picker used when the Sky dialog request fails

/// Local `tauri-plugin-dialog` save picker used when the Sky dialog request
/// fails.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	Options: Option<SaveDialog::DTOSaveDialog>,
) -> Result<Option<PathBuf>, Error_Common::ErrorCommon> {
	let mut Builder = Environment.ApplicationHandle.dialog().file();

	match Options {
		Some(options) => {
			match options.Base.Title {
				Some(title) => {
					Builder = Builder.set_title(title);
				},

				None => {},
			}

			match options.Base.DefaultPath {
				Some(path_string) => {
					let path = PathBuf::from(path_string);

					match path.parent() {
						Some(parent) => {
							Builder = Builder.set_directory(parent);
						},

						None => {},
					}

					match path.file_name().and_then(|n| n.to_str()) {
						Some(file_name) => {
							Builder = Builder.set_file_name(file_name);
						},

						None => {},
					}
				},

				None => {},
			}

			match options.Base.FilterList {
				Some(filters) => {
					for filter in filters {
						let extensions: Vec<&str> = filter
							.ExtensionList
							.iter()
							.map(AsRef::as_ref)
							.collect();

						Builder = Builder.add_filter(filter.Name, &extensions);
					}
				},

				None => {},
			}
		},

		None => {},
	}

	let Some(Picked) = Hosted::Execution::Spawn::Blocking(
		Hosted::Execution::Lane::ExecutionLane::Background,
		move || Builder.blocking_save_file(),
	)
	.await
	.await
	.map_err(|Error| {
		Error_Common::ErrorCommon::UserInterfaceInteraction {
			Reason: format!("Dialog task failed: {}", Error),
		}
	})?
	else {
		return Ok(None);
	};

	match Picked.into_path() {
		Ok(Path) => Ok(Some(Path)),

		Err(_) => {
			Err(Error_Common::ErrorCommon::UserInterfaceInteraction {
				Reason: String::from("Save dialog returned a non-path result"),
			})
		},
	}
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

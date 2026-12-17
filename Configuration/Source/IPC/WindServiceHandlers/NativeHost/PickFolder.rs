//! Wire method: `nativeHost:pickFolderAndOpen`, `:pickFileAndOpen`,
//! `:pickFileFolderAndOpen`, `:pickWorkspaceAndOpen`.
//! Reads `canSelectFiles` / `canSelectFolders` from the options object
//! and routes to the correct Tauri dialog picker type (file vs folder).
//!
//! Atom I1 (2026-04-21): before webview reload, mutate
//! ApplicationState.Workspace and fire `$deltaWorkSpaceFolders` to Cocoon so
//! extensions see the folder arrive synchronously.

use std::sync::Arc;

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::{
	ApplicationState::{
		DTO::WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO,
		State::{
			ApplicationState::ApplicationState,
			WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast,
		},
	},
	dev_log,
};

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	use std::path::PathBuf;

	use tauri_plugin_dialog::DialogExt;

	// Electron passes `(windowID, options)`; `options` is always the last
	// element so we find the first object with known picker fields.
	let Options = Arguments
		.iter()
		.rev()
		.find(|V| V.is_object())
		.cloned()
		.unwrap_or(Value::Null);

	// Honour `canSelectFiles` / `canSelectFolders` so VS Code extensions that
	// declare e.g. only `canSelectFolders: true` get the correct picker type.
	let CanSelectFiles =
		Options.get("canSelectFiles").and_then(Value::as_bool).unwrap_or(true);

	let CanSelectFolders = Options
		.get("canSelectFolders")
		.and_then(Value::as_bool)
		.unwrap_or(true);

	dev_log!(
		"folder",
		"pickFolderAndOpen requested (files={}, folders={})",
		CanSelectFiles,
		CanSelectFolders
	);

	let Handle = ApplicationHandle.clone();

	tokio::task::spawn_blocking(move || {
		let PickedPath = if CanSelectFolders {
			Handle.dialog().file().blocking_pick_folder()
		} else if CanSelectFiles {
			Handle.dialog().file().blocking_pick_file()
		} else {
			// Neither file nor folder allowed — return cancelled.
			return;
		};

		match PickedPath {
			Some(Path) => {
				let PathStr = Path.to_string();

				dev_log!("folder", "picked: {}", PathStr);

				match Handle.try_state::<Arc<ApplicationState>>() {
					Some(State) => {
						let PathBuf = PathBuf::from(&PathStr);

						let Canonical =
							PathBuf.canonicalize().unwrap_or(PathBuf.clone());

						match url::Url::from_directory_path(&Canonical) {
							Ok(URI) => {
								let Name = Canonical
									.file_name()
									.and_then(|N| N.to_str())
									.map(str::to_string)
									.unwrap_or_else(|| {
										Canonical.display().to_string()
									});

								match WorkSpaceFolderStateDTO::New(URI, Name, 0)
								{
									Ok(Dto) => {
										dev_log!(
											"folder",
											"pre-nav workspace-delta: \
											 broadcasting 1 folder to Cocoon"
										);

										UpdateWorkSpaceFoldersAndBroadcast(
											&Handle,
											&State.Workspace,
											vec![Dto],
										);
									},
									Err(Error) => {
										dev_log!(
											"folder",
											"warn: [pickFolderAndOpen] \
											 WorkSpaceFolderStateDTO::New \
											 failed: {}",
											Error
										);
									},
								}
							},

							Err(_) => {
								dev_log!(
									"folder",
									"warn: [pickFolderAndOpen] path → file \
									 URI conversion failed for {}",
									PathStr
								);
							},
						}
					},

					None => {
						dev_log!(
							"folder",
							"warn: [pickFolderAndOpen] ApplicationState not \
							 managed by Tauri - delta skipped"
						);
					},
				}

				match Handle.get_webview_window("main") {
					Some(Window) => {
						match Window.url() {
							Ok(CurrentURL) => {
								let Origin =
									CurrentURL.origin().unicode_serialization();

								let EncodedPath =
									url::form_urlencoded::Serializer::new(
										String::new(),
									)
									.append_pair("folder", &PathStr)
									.finish();

								let NewURL =
									format!("{}/?{}", Origin, EncodedPath);

								dev_log!("folder", "navigating: {}", NewURL);

								let _ = Window.navigate(match NewURL.parse() {
									Ok(TargetURL) => TargetURL,

									Err(Error) => {
										dev_log!(
											"folder",
											"warn: could not parse navigation \
											 URL: {}",
											Error
										);

										return;
									},
								});

								dev_log!(
									"folder",
									"post-nav Window.navigate() returned; \
									 webview reloading"
								);
							},

							Err(_) => {},
						}
					},

					None => {},
				}
			},

			None => {
				dev_log!("folder", "pickFolderAndOpen cancelled by user");
			},
		}
	});

	Ok(Value::Null)
}

//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Dialog::PickFolder: picks a folder and navigates
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Arguments) -> Result<Value, String>`: reads the
//!   last object argument's `canSelectFiles`/`canSelectFolders` (both default
//!   `true`), runs the matching blocking Tauri picker on a worker thread,
//!   broadcasts the chosen folder to Cocoon through
//!   `UpdateWorkSpaceFoldersAndBroadcast`, navigates the `main` window to
//!   `<origin>/?folder=<encoded path>` and returns `null`.
//! - The broadcast clears any stale `.code-workspace` configuration path
//!   (`ClearConfigurationPath = true`) before replacing folders, so opening a
//!   plain folder from a workspace file derives the folder-only identifier from
//!   the chosen folder URI. `UpdateWorkSpaceFoldersAndBroadcast` reconciles the
//!   workspace memento before emitting: it publishes/hydrates the chosen
//!   folder's workspace storage, replacing the previous snapshot.
//! - `MUST` prefer the folder picker when `canSelectFolders` is true even if
//!   `canSelectFiles` is also true (mechanism: the `if CanSelectFolders` branch
//!   order).
//! - Refuses to pick when neither flag is true or the picker is cancelled
//!   (mechanism: `else { return; }` and the `None` match arm); DTO, URL and
//!   navigation-parse failures are logged and skipped (mechanism: `match` arms
//!   with `dev_log!`).
//!
//! ## Limits
//!
//! - Returns `null` immediately; the picker runs in `spawn_blocking` and the
//!   work happens after the response.
//! - Does not surface broadcast or navigation failures to the caller.
//! - The `pickFileAndOpen`, `pickFileFolderAndOpen` and `pickWorkspaceAndOpen`
//!   wire names share this folder-picker path.

/// Opens a Tauri picker and navigates the main window to the chosen folder.
///
/// Always returns `Ok(Value::Null)`; selection work happens on a worker thread
/// and errors there are only logged.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	// Electron passes `(windowID, options)`; `options` is the last element,
	// so take the last object argument.
	let Options = Arguments
		.iter()
		.rev()
		.find(|V| V.is_object())
		.cloned()
		.unwrap_or(Value::Null);

	// Honour `canSelectFiles` / `canSelectFolders` so VS Code extensions that
	// declare e.g. only `canSelectFolders: true` get the correct picker type.
	let CanSelectFiles =
		M!(Options |> Key("canSelectFiles") |> Flagged |> Or(true));

	let CanSelectFolders =
		M!(Options |> Key("canSelectFolders") |> Flagged |> Or(true));

	dev_log!(
		"folder",
		"pickFolderAndOpen requested (files={}, folders={})",
		CanSelectFiles,
		CanSelectFolders
	);

	let Handle = ApplicationHandle.clone();

	let _ = Hosted::Execution::Spawn::Tauri_Blocking(
		Hosted::Execution::Lane::ExecutionLane::Background,
		move || {
			match if CanSelectFolders {
				Handle.dialog().file().blocking_pick_folder()
			} else if CanSelectFiles {
				Handle.dialog().file().blocking_pick_file()
			} else {
				// Neither file nor folder allowed - return cancelled.
				return;
			} {
				Some(Path) => {
					let PathStr = Path.to_string();

					dev_log!("folder", "picked: {}", PathStr);

					match Handle.try_state::<Arc<ApplicationState>>() {
						Some(State) => {
							let PathBuf = PathBuf::from(&PathStr);

							let Canonical =
								Hosted::File::Reads::Canonical::Fn(&PathBuf);

							match url::Url::from_directory_path(&Canonical) {
								Ok(URI) => {
									match WorkSpaceFolderStateDTO::New(
										URI,
										Canonical
											.file_name()
											.and_then(|N| N.to_str())
											.map(str::to_string)
											.unwrap_or_else(|| {
												Canonical.display().to_string()
											}),
										0,
									) {
										Ok(DTO) => {
											dev_log!(
												"folder",
												"pre-nav workspace-delta: \
												 broadcasting 1 folder to Cocoon"
											);

											#[cfg(not(
												feature = "ReactorWorkspaceState"
											))]
											UpdateWorkSpaceFoldersAndBroadcast(
												&Handle,
												&State,
												vec![DTO],
												true,
											);

											#[cfg(
												feature = "ReactorWorkspaceState"
											)]
											{
												let (Sender, Receiver) =
													std::sync::mpsc::channel();

												let BroadcastHandle =
													Handle.clone();

												let ApplicationState =
													State.inner().clone();

												Hosted::Execution::Spawn::Tauri(Hosted::Execution::Lane::ExecutionLane::Background,
													async move {
														UpdateWorkSpaceFoldersAndBroadcast(
															&BroadcastHandle,
															&ApplicationState,
															vec![DTO],
															true,
														)
														.await;

														// swallow-policy:
														// justified: Sender.send
														// failure means the dialog
														// future already returned;
														// expected failure
														let _ = Sender.send(());
													},
												);

												// swallow-policy: justified:
												// Receiver.recv failure means
												// the sender was dropped;
												// expected failure
												let _ = Receiver.recv();
											}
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
									// `tauri://localhost` has an opaque origin:
									// `origin()` serialises as "null", so
									// building the target from it produced
									// `null/?folder=... ` and navigation failed
									// with "relative URL without a base".
									// Mutate the current URL instead - same
									// scheme/host/path, query `folder=<path>`.
									let mut Target = CurrentURL.clone();

									Target.set_query(Some(
										&url::form_urlencoded::Serializer::new(
											String::new(),
										)
										.append_pair("folder", &PathStr)
										.finish(),
									));

									Target.set_fragment(None);

									let NewURL = Target.to_string();

									dev_log!(
										"folder",
										"navigating: {}",
										NewURL
									);

									// swallow-policy: justified: navigation is
									// best-effort after the URL was parsed and
									// logged
									let _ = Window.navigate(M!(Take_Ok(
										NewURL.parse(),
										TargetURL,
										Error,
										{
											dev_log!(
												"folder",
												"warn: could not parse navigation \
												 URL: {}",
												Error
											);

											return;
										}
									)));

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
		},
	);

	use std::path::PathBuf;

	use tauri_plugin_dialog::DialogExt;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:PickFolder",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use tauri::{AppHandle, Manager};

use crate::{
	ApplicationState::{
		DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
		State::{
			ApplicationState::StateApplicationState as ApplicationState,
			WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast::Fn as UpdateWorkSpaceFoldersAndBroadcast,
		},
	},
	dev_log,
};

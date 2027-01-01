//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Workspaces::EnterWorkSpace: enter a workspace file
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: AppHandle, RunTime: Arc<ApplicationRunTime>,
//!   Arguments: Vec<Value>) -> Result<Value, String>`: extracts the workspace
//!   path from `{path}`, `{_formatted}` or a string, reads the
//!   `.code-workspace` JSON, resolves its `folders` through
//!   `WorkspaceProvider::ToWorkspaceFolders::Fn` against the workspace file's
//!   `file:` URL, replaces the workspace folders, emits `sky://workspace/enter`
//!   and returns `null`.
//! - `MUST` record the workspace file through
//!   `WorkspaceState::SetConfigurationPath(Some(<path>))` before replacing the
//!   folders and broadcasting, so the workspace identifier and
//!   `GetConfigurationPath`/`GetWorkSpaceFile` reflect the file.
//! - After the configuration path is recorded and before the folder broadcast,
//!   `AppLifecycle::MementoWorkSpace::Fn` publishes `WorkSpaceMementoPath` for
//!   the workspace identifier (`GetWorkSpaceIdentifier`, derived from the
//!   configuration path) and hydrates `Configuration.MementoWorkSpaceStorage`
//!   from `<app_data_dir>/User/workspaceStorage/<identifier>/storage.json`.
//!   Switching workspaces therefore repoints the path and replaces the
//!   in-memory workspace snapshot with the new workspace's persisted map before
//!   `sky://workspace/enter` lets the workbench read storage.
//! - Folder resolution (relative/drive paths against the workspace file's
//!   directory, `{uri}` entries, duplicate removal, basename name fallback and
//!   sequential indexes) is owned by `ToWorkspaceFolders`; each resolved folder
//!   becomes `WorkSpaceFolderStateDTO::New(URI, Name, Index)` and is dropped if
//!   the DTO rejects it (mechanism: `filter_map`/`ok()`). A workspace file path
//!   that cannot become a `file:` URL yields no folders.
//! - Refuses a missing path, read failure or JSON parse failure by logging and
//!   returning `Ok(Value::Null)` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not surface read or parse failures to the caller; it returns `null`
//!   in every case.
//! - Does not validate that resolved folder paths exist.
//! - Folder entries without a text `path`/`uri`, with malformed URIs or with
//!   duplicate resolved URIs are dropped by `ToWorkspaceFolders`; a folder
//!   whose name exceeds the DTO limit or whose index reaches the DTO cap is
//!   dropped silently.
//! - An emit failure is logged and not returned.
//! - When the Tauri app-data directory cannot be resolved the workspace memento
//!   path is left unchanged and hydration is skipped (logged).
//! - An untitled workspace created by `CreateUntitledWorkSpace` is hydrated
//!   here only once its generated `.code-workspace` file is entered.

/// Loads a `.code-workspace` file, replaces the workspace folders and emits
/// `sky://workspace/enter`; returns `null`.
///
/// # Errors
///
/// This function always returns `Ok`; path, read and parse failures are logged
/// and reported as `null`.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	dev_log!(
		"workspaces",

		"{}",

		Store::Foundation::Vocabulary::IPC::Workspaces_Enter_Workspace
	);

	let RawArg = M!(Arguments |> First |> Clone |> Default);

	match match RawArg.as_object() {
		Some(URIObj) => {
			// Serialised `vscode.URI` - prefer the `path` field.
			M!(URIObj |> Key("path") |> Texted |> Map(str::to_string)).or_else(
				|| {
					// Sometimes the whole thing is `{ _formatted: "file:///..." }`
					M!(URIObj |> Key("_formatted") |> Texted)
						.and_then(|S| url::Url::parse(S).ok())
						.and_then(|U| U.to_file_path().ok())
						.map(|P| P.to_string_lossy().into_owned())
				},
			)
		},

		None => {
			// Plain string argument - may be a `file://...` URI or a raw POSIX
			// path.
			M!(RawArg |> Str).map(|S| {
				if S.starts_with("file://") {
					url::Url::parse(S)
						.ok()
						.and_then(|U| U.to_file_path().ok())
						.map(|P| P.to_string_lossy().into_owned())
						.unwrap_or_else(|| S.to_string())
				} else {
					S.to_string()
				}
			})
		},
	} {
		Some(FilePath) => {
			// The object shape's `path` is a URI path (`/C:/...` on Windows),
			// not a filesystem path; normalize it before reading the file. A
			// `file://` string that failed URL conversion also lands here.
			let FilePathBuf:std::path::PathBuf =
				if FilePath.starts_with("file://") {
					crate::VSCode::base::common::uri::URI::file::ToPath::Fn(
						&FilePath,
					)
				} else {
					#[cfg(windows)]
					{
						let Text = FilePath.as_str();

						if Text.len() >= 3
							&& Text.starts_with('/')

							&& Text.as_bytes()[1].is_ascii_alphabetic()

							&& Text.as_bytes()[2] == b':'
						{
							std::path::PathBuf::from(&Text[1..])
						} else {
							std::path::PathBuf::from(&FilePath)
						}
					}

					#[cfg(not(windows))]
					{
						std::path::PathBuf::from(&FilePath)
					}
				};

			let FilePath = FilePathBuf.to_string_lossy().into_owned();

			match tokio::fs::read_to_string(&FilePathBuf).await {
				Ok(Contents) => {
					match {
						let Eliminated:Result<serde_json::Value, _> =
							serde_json::from_str(&Contents);

						Eliminated
					} {
						Ok(Workspace) => {
							let mut Lifecycle = match crate::RunTime::Lifecycle::Workspace_Reload::Begin() {
								Ok(Run) => Run,

								Err(Error) => {
									dev_log!(
										"workspaces",

										"warn: [enterWorkspace] lifecycle begin refused: {}",

										Error
									);

									return Store::Foundation::Discard::Ack::Fn(
										Store::Foundation::Discard::Reason::DiscardReasonRow::New(
											"Workspace:Enter:LifecycleBeginRefused",
										),
									);
								},
							};

							let Folders:Vec<WorkSpaceFolderStateDTO> =
								match url::Url::from_file_path(&FilePathBuf) {
									Ok(ConfigURI) => {
										ToWorkspaceFolders::Fn(
											Workspace
												.get("folders")
												.and_then(Value::as_array)
												.map(Vec::as_slice)
												.unwrap_or(&[]),

											&ConfigURI,
										)
										.into_iter()
										.filter_map(|Folder| {
											WorkSpaceFolderStateDTO::New(
												Folder.URI,

												Folder.Name,

												Folder.Index,
											)
											.ok()
										})
										.collect()
									},

									// A workspace path that is not absolute
									// cannot be turned into a `file:` URL, so
									// no folder can be resolved against it.
									Err(_) => Vec::new(),
								};

							// Record the configuration file before replacing
							// folders: the broadcast derives the workspace wire
							// identifier from `GetConfigurationPath`, and
							// `GetConfigurationPath`/`GetWorkSpaceFile` must
							// already reflect this file.
							#[cfg(not(feature = "ReactorWorkspaceState"))]
							(&RunTime.Environment.ApplicationState)
								.Workspace
								.SetConfigurationPath(Some(
									FilePathBuf.clone(),
								));

							#[cfg(feature = "ReactorWorkspaceState")]
							(&RunTime.Environment.ApplicationState)
								.Workspace
								.SetConfigurationPath(Some(FilePathBuf.clone()))
								.await;

							if let Err(Error) = crate::RunTime::Lifecycle::Workspace_Reload::Start(&mut Lifecycle) {
								dev_log!(
									"workspaces",

									"warn: [enterWorkspace] lifecycle start refused: {}",

									Error
								);

								return Store::Foundation::Discard::Ack::Fn(
									Store::Foundation::Discard::Reason::DiscardReasonRow::New(
										"Workspace:Enter:LifecycleStartRefused",
									),
								);
							}

							// Publish this workspace's memento file and hydrate
							// its persisted snapshot before the folder
							// broadcast and `sky://workspace/enter`, so the
							// workbench's first `storage:getItems` sees the
							// restored keys. The identifier hashes the
							// configuration path just recorded above; a missing
							// app-data directory skips hydration and leaves any
							// previous path untouched.
							match crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Resolve::Fn(
								&ApplicationHandle,
							) {
								Ok(AppDataDir) => {
									let Identifier =
										(&RunTime.Environment.ApplicationState)
											.GetWorkSpaceIdentifier()
											.unwrap_or_else(|Error| {
												dev_log!(
													"workspaces",

													"warn: [enterWorkspace] \
												 workspace identifier \
												 unavailable: {}",
													Error
												);

												"NO_WORKSPACE".to_string()
											});

									// swallow-policy: justified: workspace memento save returns the snapshot path; not a failure
									let _ = crate::Binary::Main::AppLifecycle::MementoWorkSpace::Fn(
										&RunTime.Environment.ApplicationState,

										&AppDataDir,

										&Identifier,
									)
									.await;
								},

								Err(Error) => {
									dev_log!(
										"workspaces",

										"warn: [enterWorkspace] app data \
										 directory unavailable; workspace \
										 memento not hydrated: {}",
										Error
									);
								},
							}

							#[cfg(not(feature = "ReactorWorkspaceState"))]
							UpdateWorkSpaceFoldersAndBroadcast(
								&ApplicationHandle,

								&RunTime.Environment.ApplicationState,

								Folders,

								false,
							);

							#[cfg(feature = "ReactorWorkspaceState")]
							UpdateWorkSpaceFoldersAndBroadcast(
								&ApplicationHandle,

								&RunTime.Environment.ApplicationState,

								Folders,

								false,
							)
							.await;

							match ApplicationHandle.emit(
								"sky://workspace/enter",

								serde_json::json!({ "uri": FilePath }),
							) {
								Err(Error) => {
									dev_log!(
										"workspaces",

										"warn: [enterWorkspace] sky emit \
										 failed: {}",
										Error
									);
								},

								Ok(_) => {},
							}

							if let Err(Error) = crate::RunTime::Lifecycle::Workspace_Reload::Restore(&mut Lifecycle) {
								dev_log!(
									"workspaces",

									"warn: [enterWorkspace] lifecycle restore refused: {}",

									Error
								);
							}

							dev_log!(
								"workspaces",

								"[enterWorkspace] loaded workspace from {}",

								FilePath
							);

							// Signal the workbench to reload its workspace
							// context (sidebar tree, title bar, breadcrumb).
							use tauri::Emitter;
						},

						Err(Error) => {
							dev_log!(
								"workspaces",

								"warn: [enterWorkspace] JSON parse failed for \
								 {}: {}",
								FilePath,

								Error
							);
						},
					}
				},

				Err(Error) => {
					dev_log!(
						"workspaces",

						"warn: [enterWorkspace] read failed for {}: {}",

						FilePath,

						Error
					);
				},
			}
		},

		None => {
			dev_log!(
				"workspaces",

				"warn: [enterWorkspace] no path in arguments"
			);
		},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Workspaces:EnterWorkSpace",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use tauri::{AppHandle, Manager};

use crate::{
	ApplicationState::{
		DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
		State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast::Fn as UpdateWorkSpaceFoldersAndBroadcast,
	},
	Environment::Workspace::WorkspaceProvider::ToWorkspaceFolders,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};

//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Workspaces::EnterWorkSpace: enter a workspace file
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: AppHandle, RunTime: Arc<ApplicationRunTime>,
//!   Arguments: Vec<Value>) -> Result<Value, String>`: extracts the workspace
//!   path from `{path}`, `{_formatted}` or a string, reads the
//!   `.code-workspace` JSON, resolves each `folders[].path` relative to the
//!   file's directory, replaces the workspace folders, emits
//!   `sky://workspace/enter` and returns `null`.
//! - `MUST` resolve relative folder paths against the workspace file's parent
//!   directory.
//! - Refuses a missing path, read failure or JSON parse failure by logging and
//!   returning `Ok(Value::Null)` (mechanism: `match`); skips folder entries
//!   without a text `path` or whose resolved path is not a valid `file://`
//!   URL (mechanism: `filter_map`/`ok()`).
//!
//! ## Limits
//!
//! - Does not surface read or parse failures to the caller; it returns `null`
//!   in every case.
//! - Does not validate that resolved folder paths exist.
//! - An emit failure is logged and not returned.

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
							let Folders:Vec<WorkSpaceFolderStateDTO> = {
								let Eliminated:Vec<WorkSpaceFolderStateDTO> = M!(Workspace
								|> Key("folders")

								|> Listed
								|> Map(|Array| {
									Array
										.iter()
										.enumerate()
										.filter_map(|(Index, Entry)| {
											let FolderPath = M!(Entry
												|> Key("path")
												|> Texted)?;

											// Resolve relative paths
											// against the directory that
											// contains the .code-workspace
											// file.
											let Resolved =
												if std::path::Path::new(
													FolderPath,
												)
												.is_absolute()

												{
													std::path::PathBuf::from(
														FolderPath,
													)
												} else {
													FilePathBuf
														.parent()
														.unwrap_or_else(
															|| {
																std::path::Path::new(
																	"/",
																)
															},
														)
														.join(FolderPath)
												};

											// `URL::from_file_path` gives a
											// Windows drive path the canonical
											// `file:///C:/...` form; the literal
											// prefix produced `file://C:\...`,
											// which parses to the wrong path.
											let URI =
												url::Url::from_file_path(&Resolved)
													.ok()?;

											let Name =
												M!(Entry |> Key("name") |> Texted |> Or(""))
													.to_string();

											WorkSpaceFolderStateDTO::New(
												URI, Name, Index,
											)
											.ok()
										})
										.collect()
								})

								|> Default);

								Eliminated
							};

							#[cfg(not(feature = "ReactorWorkspaceState"))]
							UpdateWorkSpaceFoldersAndBroadcast(
								&ApplicationHandle,

								&(&RunTime.Environment.ApplicationState)
									.Workspace,

								Folders,
							);

							#[cfg(feature = "ReactorWorkspaceState")]
							UpdateWorkSpaceFoldersAndBroadcast(
								&ApplicationHandle,

								&(&RunTime.Environment.ApplicationState)
									.Workspace,

								Folders,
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
		Store::Foundation::Discard::Reason::Struct::New(
			"Workspaces:EnterWorkSpace",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use tauri::AppHandle;

use crate::{
	ApplicationState::{
		DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
		State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast::Fn as UpdateWorkSpaceFoldersAndBroadcast,
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

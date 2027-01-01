//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter: workspaces command router
//!
//! ## Contract
//!
//! - `route(ApplicationHandle: AppHandle, RunTime: Arc<ApplicationRunTime>,
//!   command: &str, Arguments: Vec<Value>) -> Option<Result<Value, String>>`:
//!   routes `workspaces:*` commands for folder lifecycle, recently-opened
//!   bookkeeping, enter/create/delete, identifier, display name and dirty
//!   workspaces; returns `Some` with the handler result.
//! - `MUST` dedupe recent workspace and file entries by URI and cap each list
//!   at 50.
//! - Refuses any other command with `None` (mechanism: `Compositional::Lookup!`
//!   fallback); returns a `null` identifier when there is no first workspace
//!   folder (mechanism: `match`); ignores empty recent URIs or entries
//!   (mechanism: empty checks).
//!
//! ## Limits
//!
//! - Does not validate workspace folder paths.
//! - `getWorkspaceIdentifier` derives the id from a `DefaultHasher` of the
//!   first folder URI and always returns `configPath: null`.
//! - Does not persist recent lists itself; `RecentlyOpened` owns storage.

/// Routes a `workspaces:*` command to its handler and returns `Some` with the
/// handler result, or `None` when the command is not a workspace command.
pub(crate) async fn route(
	ApplicationHandle: tauri::AppHandle,

	RunTime: Arc<ApplicationRunTime>,

	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Lookup! {
		Match: command,

		Rows: {
			// Primary workspace folder lifecycle
			Store::Foundation::Vocabulary::IPC::Workspaces_Get_Folders
			| Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace_Folders
			| Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace => {
				dev_log!("workspaces", "{}", command);

				Some(WorkSpacesGetFolders::Fn(RunTime.clone()).await)
			},

			Store::Foundation::Vocabulary::IPC::Workspaces_Add_Folder | Store::Foundation::Vocabulary::IPC::Workspaces_Add_Work_Space_Folders => {
				dev_log!("workspaces", "{}", command);

				Some(WorkSpacesAddFolder::Fn(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Folder | Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Work_Space_Folders => {
				dev_log!("workspaces", "{}", command);

				Some(WorkSpacesRemoveFolder::Fn(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Workspaces_Get_Name => {
				dev_log!("workspaces", "{}", command);

				Some(WorkSpacesGetName::Fn(RunTime.clone()).await)
			},

			// Recently-opened bookkeeping
			Store::Foundation::Vocabulary::IPC::Workspaces_Get_Recently_Opened => {
				dev_log!("workspaces", "workspaces:getRecentlyOpened");

				Some(ReadRecentlyOpened())
			},

			Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Recently_Opened => {
				dev_log!("workspaces", "workspaces:removeRecentlyOpened");

				let URI = ArgString(&Arguments, 0);

				if !URI.is_empty() {
					MutateRecentlyOpened(|List| {
						match List
							.get_mut("workspaces")
							.and_then(|V| V.as_array_mut())

						{
							Some(Workspaces) => {
								Workspaces.retain(|Entry| {
									M!(Entry |> Key("uri") |> Texted |> Or(""))

										!= URI
								});
							},

							None => {},
						}

						match List.get_mut("files").and_then(|V| V.as_array_mut()) {
							Some(Files) => {
								Files.retain(|Entry| {
									M!(Entry |> Key("uri") |> Texted |> Or(""))

										!= URI
								});
							},

							None => {},
						}
					});
				}

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Workspaces:WorkSpacesRouter")))
			},

			Store::Foundation::Vocabulary::IPC::Workspaces_Add_Recently_Opened => {
				dev_log!("workspaces", "workspaces:addRecentlyOpened");

				// VS Code passes `[{ workspace?, folderUri?, fileUri?, label? },
				// ...]`.
				let Entries:Vec<Value> = M!(
					Arguments
						|> First
						|> Listed
						|> Map(|V| V.clone())
						|> Default
				);

				if !Entries.is_empty() {
					MutateRecentlyOpened(|List| {
						let Workspaces = M!(List
							.get_mut("workspaces")
							.and_then(|V| V.as_array_mut())
							.map(|V| std::mem::take(V))
							|> Default);

						let Files = M!(List
							.get_mut("files")
							.and_then(|V| V.as_array_mut())
							.map(|V| std::mem::take(V))
							|> Default);

						let mut MergedWorkSpaces = Workspaces;

						let mut MergedFiles = Files;

						for Entry in Entries {
							let Folder = M!(
								Entry
									|> Key("folderUri")
									|> Clone
									|> Or_Else(|| M!(Entry
										|> Key("workspace")
										|> Child("configPath")
										|> Clone))
							);

							let File = M!(Entry |> Key("fileUri") |> Clone);

							match Folder.and_then(|V| v_str(&V)) {
								Some(FolderURI) => {
									MergedWorkSpaces.retain(|E| {
										M!(E |> Key("uri") |> Texted |> Or(""))

											!= FolderURI
									});

									let mut Item = serde_json::Map::new();

									Item.insert("uri".into(), json!(FolderURI));

									match M!(Entry |> Key("label") |> Texted) {
										Some(Label) => {
											Item.insert(
												"label".into(),

												json!(Label),
											);
										},

										None => {},
									}

									MergedWorkSpaces.insert(0, Value::Object(Item));
								},

								None => {},
							}

							match File.and_then(|V| v_str(&V)) {
								Some(FileURI) => {
									MergedFiles.retain(|E| {
										M!(E |> Key("uri") |> Texted |> Or(""))

											!= FileURI
									});

									let mut Item = serde_json::Map::new();

									Item.insert("uri".into(), json!(FileURI));

									MergedFiles.insert(0, Value::Object(Item));
								},

								None => {},
							}
						}

						// Cap at 50 each - matches VS Code's default.
						MergedWorkSpaces.truncate(50);

						MergedFiles.truncate(50);

						List.insert(
							"workspaces".into(),

							Value::Array(MergedWorkSpaces),
						);

						List.insert("files".into(), Value::Array(MergedFiles));
					});
				}

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Workspaces:WorkSpacesRouter")))
			},

			Store::Foundation::Vocabulary::IPC::Workspaces_Clear_Recently_Opened => {
				dev_log!("workspaces", "workspaces:clearRecentlyOpened");

				MutateRecentlyOpened(|List| {
					List.insert("workspaces".into(), json!([]));

					List.insert("files".into(), json!([]));
				});

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Workspaces:WorkSpacesRouter")))
			},

			// Workspace enter/create/delete
			Store::Foundation::Vocabulary::IPC::Workspaces_Enter_Workspace => {
				Some(
					EnterWorkSpace::Fn(
						ApplicationHandle.clone(),

						RunTime.clone(),

						Arguments,
					)
					.await,
				)
			},

			Store::Foundation::Vocabulary::IPC::Workspaces_Create_Untitled_Workspace => {
				Some(CreateUntitledWorkSpace::Fn(ApplicationHandle.clone()).await)
			},

			Store::Foundation::Vocabulary::IPC::Workspaces_Delete_Untitled_Workspace => {
				Some(
					DeleteUntitledWorkSpace::Fn(
						ApplicationHandle.clone(),

						Arguments,
					)
					.await,
				)
			},

			// Workspace identifier derivation (hash of first folder URI)
			Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace_Identifier => {
				let Folders = (&RunTime.Environment.ApplicationState.Workspace)
					.GetWorkSpaceFolders();

				match Folders.first() {
					Some(First) => {
						use std::{collections::hash_map::DefaultHasher, hash::{Hash, Hasher}};

						let mut Hasher = DefaultHasher::new();

						First.URI.as_str().hash(&mut Hasher);

						let ID = format!("{:016x}", Hasher.finish());

						Some(Ok(json!({
							"id": ID,
							"configPath": Value::Null,
							"uri": First.URI.to_string(),
						})))
					},

					None => Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Workspaces:WorkSpacesRouter"))),
				}
			},

			// Workspace display name (delegates to LabelGetWorkSpace)
			Store::Foundation::Vocabulary::IPC::Workspaces_Get_Work_Space_Name => {
				Some(LabelGetWorkSpace::Fn(RunTime.clone()).await)
			},

			// Hot-exit backup check - query real dirty state from WorkingCopy.
			Store::Foundation::Vocabulary::IPC::Workspaces_Get_Dirty_Workspaces => {
				let DirtyURIs = RunTime
					.Environment
					.ApplicationState
					.Feature
					.WorkingCopy
					.GetAllDirty();

				Some(Ok(serde_json::json!(DirtyURIs)))
			},
		},

		Fallback: None,
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::{
		Editor::{
			UI::Workspaces::{
				WorkSpacesAddFolder,
				WorkSpacesGetFolders,
				WorkSpacesGetName,
				WorkSpacesRemoveFolder,
			},
			Workspaces::{
				CreateUntitledWorkSpace,
				DeleteUntitledWorkSpace,
				EnterWorkSpace,
			},
		},
		Shared::Utilities::{
			Path::RecentlyOpened::{
				Mutate::Fn as MutateRecentlyOpened,
				Read::Fn as ReadRecentlyOpened,
			},
			Wire::JSONValueHelpers::{
				ArgString::Fn as ArgString,
				Fn::Fn as v_str,
			},
		},
		Workspace::Navigation::Label::LabelGetWorkSpace,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};

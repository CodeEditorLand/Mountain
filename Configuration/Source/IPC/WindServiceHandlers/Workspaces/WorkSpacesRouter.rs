//! Workspaces command router — all `workspaces:*` IPC commands.

use std::sync::Arc;

use FactoryMacro::T;
use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::{
		Navigation::LabelGetWorkSpace,
		UI::{
			WorkSpacesAddFolder,
			WorkSpacesGetFolders,
			WorkSpacesGetName,
			WorkSpacesRemoveFolder,
		},
		Utilities::{
			JSONValueHelpers::{Fn as v_str, arg_string},
			RecentlyOpened::{
				Mutate::Fn as MutateRecentlyOpened,
				Read::Fn as ReadRecentlyOpened,
			},
		},
		Workspaces::{
			CreateUntitledWorkSpace,
			DeleteUntitledWorkSpace,
			EnterWorkSpace,
		},
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Routes workspaces commands. Returns Some(result) for handled commands,
/// None otherwise.
pub(crate) async fn route(
	ApplicationHandle:tauri::AppHandle,

	RunTime:Arc<ApplicationRunTime>,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	match command {
		// Primary workspace folder lifecycle
		"workspaces:getFolders"
		| "workspaces:getWorkspaceFolders"
		| "workspaces:getWorkspace" => {
			dev_log!("workspaces", "{}", command);

			Some(WorkSpacesGetFolders::Fn(RunTime.clone()).await)
		},

		"workspaces:addFolder" | "workspaces:addWorkSpaceFolders" => {
			dev_log!("workspaces", "{}", command);

			Some(WorkSpacesAddFolder::Fn(RunTime.clone(), Arguments).await)
		},

		"workspaces:removeFolder" | "workspaces:removeWorkSpaceFolders" => {
			dev_log!("workspaces", "{}", command);

			Some(WorkSpacesRemoveFolder::Fn(RunTime.clone(), Arguments).await)
		},

		"workspaces:getName" => {
			dev_log!("workspaces", "{}", command);

			Some(WorkSpacesGetName::Fn(RunTime.clone()).await)
		},

		// Recently-opened bookkeeping
		"workspaces:getRecentlyOpened" => {
			dev_log!("workspaces", "workspaces:getRecentlyOpened");

			Some(ReadRecentlyOpened())
		},

		"workspaces:removeRecentlyOpened" => {
			dev_log!("workspaces", "workspaces:removeRecentlyOpened");

			let URI = arg_string(&Arguments, 0);

			if !URI.is_empty() {
				MutateRecentlyOpened(|List| {
					match List
						.get_mut("workspaces")
						.and_then(|V| V.as_array_mut())
					{
						Some(Workspaces) => {
							Workspaces.retain(|Entry| {
								Entry
									.get("uri")
									.and_then(|V| V.as_str())
									.unwrap_or("")
									!= URI
							});
						},

						None => {},
					}

					match List.get_mut("files").and_then(|V| V.as_array_mut()) {
						Some(Files) => {
							Files.retain(|Entry| {
								Entry
									.get("uri")
									.and_then(|V| V.as_str())
									.unwrap_or("")
									!= URI
							});
						},

						None => {},
					}
				});
			}

			Some(Ok(Value::Null))
		},

		"workspaces:addRecentlyOpened" => {
			dev_log!("workspaces", "workspaces:addRecentlyOpened");

			// VS Code passes `[{ workspace?, folderUri?, fileUri?, label? },
			// ...]`.
			let Entries:Vec<Value> = T!(Arguments
				.first()
				.and_then(|V| V.as_array())
				.cloned()
				|> Default);

			if !Entries.is_empty() {
				MutateRecentlyOpened(|List| {
					let Workspaces = T!(List
						.get_mut("workspaces")
						.and_then(|V| V.as_array_mut())
						.map(|V| std::mem::take(V))
						|> Default);

					let Files = T!(List
						.get_mut("files")
						.and_then(|V| V.as_array_mut())
						.map(|V| std::mem::take(V))
						|> Default);

					let mut MergedWorkSpaces = Workspaces;

					let mut MergedFiles = Files;

					for Entry in Entries {
						let Folder =
							Entry.get("folderUri").cloned().or_else(|| {
								Entry
									.get("workspace")
									.and_then(|W| W.get("configPath").cloned())
							});

						let File = Entry.get("fileUri").cloned();

						match Folder.and_then(|V| v_str(&V)) {
							Some(FolderURI) => {
								MergedWorkSpaces.retain(|E| {
									E.get("uri")
										.and_then(|V| V.as_str())
										.unwrap_or("")
										!= FolderURI
								});

								let mut Item = serde_json::Map::new();

								Item.insert("uri".into(), json!(FolderURI));

								match Entry
									.get("label")
									.and_then(|V| V.as_str())
								{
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
									E.get("uri")
										.and_then(|V| V.as_str())
										.unwrap_or("")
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

			Some(Ok(Value::Null))
		},

		"workspaces:clearRecentlyOpened" => {
			dev_log!("workspaces", "workspaces:clearRecentlyOpened");

			MutateRecentlyOpened(|List| {
				List.insert("workspaces".into(), json!([]));

				List.insert("files".into(), json!([]));
			});

			Some(Ok(Value::Null))
		},

		// Workspace enter/create/delete
		"workspaces:enterWorkspace" => {
			Some(
				EnterWorkSpace::Fn(
					ApplicationHandle.clone(),
					RunTime.clone(),
					Arguments,
				)
				.await,
			)
		},

		"workspaces:createUntitledWorkspace" => {
			Some(CreateUntitledWorkSpace::Fn(ApplicationHandle.clone()).await)
		},

		"workspaces:deleteUntitledWorkspace" => {
			Some(
				DeleteUntitledWorkSpace::Fn(
					ApplicationHandle.clone(),
					Arguments,
				)
				.await,
			)
		},

		// Workspace identifier derivation (hash of first folder URI)
		"workspaces:getWorkspaceIdentifier" => {
			let Workspace = &RunTime.Environment.ApplicationState.Workspace;

			let Folders = Workspace.GetWorkSpaceFolders();

			match Folders.first() {
				Some(First) => {
					use std::{
						collections::hash_map::DefaultHasher,
						hash::{Hash, Hasher},
					};

					let mut Hasher = DefaultHasher::new();

					First.URI.as_str().hash(&mut Hasher);

					let ID = format!("{:016x}", Hasher.finish());

					Some(Ok(json!({
						"id": ID,
						"configPath": Value::Null,
						"uri": First.URI.to_string(),
					})))
				},

				None => Some(Ok(Value::Null)),
			}
		},

		// Workspace display name (delegates to LabelGetWorkSpace)
		"workspaces:getWorkSpaceName" => {
			Some(LabelGetWorkSpace::Fn(RunTime.clone()).await)
		},

		// Hot-exit backup check — query real dirty state from WorkingCopy.
		"workspaces:getDirtyWorkspaces" => {
			let DirtyUris = RunTime
				.Environment
				.ApplicationState
				.Feature
				.WorkingCopy
				.GetAllDirty();

			Some(Ok(serde_json::json!(DirtyUris)))
		},

		_ => None,
	}
}

//! # Mountain::RPC::CocoonService::GenericRequest::Dispatcher
//!
//! ## What this is
//!
//! Dispatcher for the legacy `process_mountain_request` gRPC endpoint: method
//! names (and aliases) resolve to a `Route` discriminant through one
//! `Lazy<HashMap>` lookup, then a single `match` invokes the atom handler —
//! file system, commands, dialogs, `openExternal`, `showTextDocument`, secrets
//! and language-feature routes.
//!
//! ## What it refuses
//!
//! - Unknown methods: `Status::unimplemented`/error; unparseable params: JSON
//!   `null` defaults.

use std::collections::HashMap;

use once_cell::sync::Lazy;
use serde_json::json;
use tonic::{Request, Response, Status};
use url::Url;
use CommonLibrary::{
	LanguageFeature::{DTO::Position, Registry::Trait as _},
	UserInterface::DTO::Severity,
};
use ::Vine::Generated::{GenericRequest as GenericRequestMsg, GenericResponse};

use super::{Commands, FileSystem, Secrets, WindowDialogs};
use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Dispatch target for one generic-request method name (aliases share a
/// variant).
#[derive(Clone, Copy)]
enum Route {
	FsReadFile,

	FsWriteFile,

	FsStat,

	FsReaddir,

	FsCreateDir,

	FsDelete,

	FsRename,

	CommandsExecute,

	ExecuteCommand,

	UnregisterCommand,

	ShowOpenDialog,

	ShowSaveDialog,

	ShowInputBox,

	OpenExternal,

	ShowTextDocument,

	ShowInformation,

	ShowWarning,

	ShowError,

	CreateStatusBarItem,

	SetStatusBarText,

	CreateWebviewPanel,

	SetWebviewHTML,

	FindFiles,

	FindTextInFiles,

	OpenDocument,

	SaveAll,

	ApplyEdit,

	GetSecret,

	StoreSecret,

	DeleteSecret,

	ReadFileURI,

	WriteFileURI,

	StatURI,

	ReaddirURI,

	CallHierarchy,

	TypeHierarchy,
}

static Routes:Lazy<HashMap<&'static str, Route>> = Lazy::new(|| {
	HashMap::from([
		// ---- File System ---- (Cocoon FileSystemService uses these paths)
		("fs.readFile", Route::FsReadFile),
		(Store::Vocabulary::IPC::File_Read, Route::FsReadFile),
		("fs.writeFile", Route::FsWriteFile),
		(Store::Vocabulary::IPC::File_Write, Route::FsWriteFile),
		("fs.stat", Route::FsStat),
		(Store::Vocabulary::IPC::File_Stat, Route::FsStat),
		("fs.listDir", Route::FsReaddir),
		("fs.readdir", Route::FsReaddir),
		(Store::Vocabulary::IPC::File_Readdir, Route::FsReaddir),
		("fs.createDir", Route::FsCreateDir),
		(Store::Vocabulary::IPC::File_Mkdir, Route::FsCreateDir),
		("fs.delete", Route::FsDelete),
		(Store::Vocabulary::IPC::File_Delete, Route::FsDelete),
		("fs.rename", Route::FsRename),
		(Store::Vocabulary::IPC::File_Move, Route::FsRename),
		// ---- Commands ----
		("commands.execute", Route::CommandsExecute),
		("executeCommand", Route::ExecuteCommand),
		("unregisterCommand", Route::UnregisterCommand),
		// ---- Window dialogs (Window.ts method names) ----
		("UserInterface.ShowOpenDialog", Route::ShowOpenDialog),
		("UserInterface.ShowSaveDialog", Route::ShowSaveDialog),
		("UserInterface.ShowInputBox", Route::ShowInputBox),
		// ---- Native shell operations ----
		("openExternal", Route::OpenExternal),
		// ---- Window (Cocoon MountaingRPCClient format) ----
		("showTextDocument", Route::ShowTextDocument),
		("showInformation", Route::ShowInformation),
		("showWarning", Route::ShowWarning),
		("showError", Route::ShowError),
		("createStatusBarItem", Route::CreateStatusBarItem),
		("setStatusBarText", Route::SetStatusBarText),
		("createWebviewPanel", Route::CreateWebviewPanel),
		("setWebviewHtml", Route::SetWebviewHTML),
		// ---- Workspace (Cocoon MountaingRPCClient format) ----
		("findFiles", Route::FindFiles),
		("findTextInFiles", Route::FindTextInFiles),
		("openDocument", Route::OpenDocument),
		("saveAll", Route::SaveAll),
		("applyEdit", Route::ApplyEdit),
		// ---- Secret Storage (Cocoon MountaingRPCClient format) ----
		("getSecret", Route::GetSecret),
		("storeSecret", Route::StoreSecret),
		("deleteSecret", Route::DeleteSecret),
		// ---- FS aliases (Cocoon MountaingRPCClient uses different key names)
		// ----
		("readFile", Route::ReadFileURI),
		("writeFile", Route::WriteFileURI),
		("stat", Route::StatURI),
		("readdir", Route::ReaddirURI),
		// ---- Call Hierarchy / Type Hierarchy (T1.5 Approach A) ----
		("$provideCallHierarchyItems", Route::CallHierarchy),
		("prepareCallHierarchy", Route::CallHierarchy),
		("$provideTypeHierarchyItems", Route::TypeHierarchy),
		("prepareTypeHierarchy", Route::TypeHierarchy),
	])
});

pub async fn Fn(
	Service:&CocoonServiceImpl,

	request:Request<GenericRequestMsg>,
) -> Result<Response<GenericResponse>, Status> {
	let Request = request.into_inner();

	let RequestID = Request.request_identifier;

	dev_log!(
		"cocoon",
		"[CocoonService] generic request: method={} id={}",
		Request.method,
		RequestID
	);

	// Deserialise the generic parameter bytes as a JSON value
	let Params:serde_json::Value = match Request.parameter.is_empty() {
		true => serde_json::Value::Null,

		false => {
			serde_json::from_slice(&Request.parameter)
				.unwrap_or(serde_json::Value::Null)
		},
	};

	let Route = match Routes.get(Request.method.as_str()) {
		Some(Route) => *Route,

		None => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] Unknown generic method: {}",
				Request.method
			);

			return Ok(FileSystem::Err::Fn(
				RequestID,
				-32601,
				format!("Method '{}' not found", Request.method),
			));
		},
	};

	let Environment = &Service.environment;

	let Reply = match Route {
		Route::FsReadFile => FileSystem::ReadFile::Fn(RequestID, Params).await,

		Route::FsWriteFile => {
			FileSystem::WriteFile::Fn(RequestID, Params).await
		},

		Route::FsStat => FileSystem::Stat::Fn(RequestID, Params).await,

		Route::FsReaddir => FileSystem::Readdir::Fn(RequestID, Params).await,

		Route::FsCreateDir => {
			FileSystem::CreateDir::Fn(RequestID, Params).await
		},

		Route::FsDelete => FileSystem::Delete::Fn(RequestID, Params).await,

		Route::FsRename => FileSystem::Rename::Fn(RequestID, Params).await,

		Route::CommandsExecute => {
			Commands::Execute::Fn(RequestID, Params, Environment).await
		},

		Route::ExecuteCommand => {
			Commands::ExecuteCommand::Fn(RequestID, Params, Environment).await
		},

		Route::UnregisterCommand => {
			Commands::UnregisterCommand::Fn(RequestID, Params, Environment)
				.await
		},

		Route::ShowOpenDialog => {
			WindowDialogs::ShowOpenDialog::Fn(RequestID, Params, Environment)
				.await
		},

		Route::ShowSaveDialog => {
			WindowDialogs::ShowSaveDialog::Fn(RequestID, Params, Environment)
				.await
		},

		Route::ShowInputBox => {
			WindowDialogs::ShowInputBox::Fn(RequestID, Params, Environment)
				.await
		},

		Route::OpenExternal => {
			WindowDialogs::OpenExternal::Fn(RequestID, Params, Environment)
		},

		Route::ShowTextDocument => {
			WindowDialogs::ShowTextDocument::Fn(RequestID, Params, Environment)
		},

		Route::ShowInformation => {
			WindowDialogs::ShowMessage::Fn(
				RequestID,
				Params,
				Environment,
				Severity::Enum::Info,
			)
			.await
		},

		Route::ShowWarning => {
			WindowDialogs::ShowMessage::Fn(
				RequestID,
				Params,
				Environment,
				Severity::Enum::Warning,
			)
			.await
		},

		Route::ShowError => {
			WindowDialogs::ShowMessage::Fn(
				RequestID,
				Params,
				Environment,
				Severity::Enum::Error,
			)
			.await
		},

		Route::CreateStatusBarItem => {
			WindowDialogs::CreateStatusBarItem::Fn(
				RequestID,
				Params,
				Environment,
			)
		},

		Route::SetStatusBarText => {
			WindowDialogs::SetStatusBarText::Fn(RequestID, Params, Environment)
		},

		Route::CreateWebviewPanel => {
			WindowDialogs::CreateWebviewPanel::Fn(
				RequestID,
				Params,
				Environment,
			)
		},

		Route::SetWebviewHTML => {
			WindowDialogs::SetWebviewHTML::Fn(RequestID, Params, Environment)
		},

		Route::OpenDocument => {
			WindowDialogs::OpenDocument::Fn(RequestID, Params, Environment)
		},

		Route::SaveAll => {
			WindowDialogs::SaveAll::Fn(RequestID, Params, Environment)
		},

		Route::ApplyEdit => {
			WindowDialogs::ApplyEdit::Fn(RequestID, Params, Environment)
		},

		Route::GetSecret => {
			Secrets::Get::Fn(RequestID, Params, Environment).await
		},

		Route::StoreSecret => {
			Secrets::Store::Fn(RequestID, Params, Environment).await
		},

		Route::DeleteSecret => {
			Secrets::Delete::Fn(RequestID, Params, Environment).await
		},

		Route::ReadFileURI => {
			FileSystem::ReadFileURI::Fn(RequestID, Params).await
		},

		Route::WriteFileURI => {
			FileSystem::WriteFileURI::Fn(RequestID, Params).await
		},

		Route::StatURI => FileSystem::StatURI::Fn(RequestID, Params).await,

		Route::ReaddirURI => {
			FileSystem::ReaddirURI::Fn(RequestID, Params).await
		},

		// `findFiles` / `findTextInFiles` are called by Cocoon's
		// `workspace.findFiles()` / `workspace.findTextInFiles()`
		// API shims. Delegate to the real trait implementations
		// (`WorkspaceProvider::FindFilesInWorkSpace`,
		// `SearchProvider::TextSearch`) which use `ignore::WalkBuilder`
		// + `grep-searcher` - respecting `.gitignore`, doing parallel
		// walks, and producing properly-constructed `Url` results.
		Route::FindFiles => {
			use CommonLibrary::{Workspace, Workspace::Provider::Trait as _};

			let Include = M!(Alias_Valued(
				Params,
				"pattern",
				"include",
				serde_json::Value::String("**".into())
			));

			let Exclude = M!(
				Params
					|> Key("exclude")
					|> Clone
					|> Filtered(|V| !V.is_null())
			);

			let MaxResults = M!(Params |> Key("maxResults") |> Numbered |> Map(|N| N as usize));

			let UseIgnoreFiles =
				M!(Params |> Key("useIgnoreFiles") |> Flagged |> Or(true));

			let FollowSymlinks =
				M!(Params |> Key("followSymlinks") |> Flagged |> Or(false));

			match Environment
				.FindFilesInWorkSpace(
					Include,
					Exclude,
					MaxResults,
					UseIgnoreFiles,
					FollowSymlinks,
				)
				.await
			{
				Ok(URLs) => {
					FileSystem::Ok::Fn(
						RequestID,
						&json!({ "uris": URLs.into_iter().map(|U| U.to_string()).collect::<Vec<_>>() }),
					)
				},

				Err(Error) => {
					FileSystem::Err::Fn(
						RequestID,
						-32000,
						format!("findFiles: {}", Error),
					)
				},
			}
		},

		Route::FindTextInFiles => {
			use CommonLibrary::{Search, Search::Trait as _};

			// VS Code's `workspace.findTextInFiles` takes a
			// `TextSearchQuery` in field `pattern` (or passed flat
			// at the top level). Accept both shapes.
			let QueryValue = match M!(Params |> Key("pattern") |> Clone) {
				Some(V) if V.is_object() => V,

				Some(V) if V.is_string() => {
					json!({
						"pattern": V.as_str().unwrap_or(""),
						"isRegExp": M!(Params |> Key("isRegExp") |> Flagged |> Or(false)),
						"isCaseSensitive": M!(Params |> Key("isCaseSensitive") |> Flagged |> Or(false)),
						"isWordMatch": M!(Params |> Key("isWordMatch") |> Flagged |> Or(false)),
					})
				},

				_ => Params.clone(),
			};

			let OptionsValue = M!(Params |> Key("options") |> Clone |> Null);

			match Environment.TextSearch(QueryValue, OptionsValue).await {
				Ok(Matches) => {
					FileSystem::Ok::Fn(
						RequestID,
						&json!({ "matches": Matches }),
					)
				},

				Err(Error) => {
					FileSystem::Err::Fn(
						RequestID,
						-32000,
						format!("findTextInFiles: {}", Error),
					)
				},
			}
		},

		// These method names come from Cocoon's language provider when the
		// user triggers F12 / Go to References / Call Hierarchy. They use
		// the generic JSON request channel instead of typed proto methods
		// because `PrepareCallHierarchy` was never added to Vine.proto.
		// Params shape: `{ uri, position: { line, character } }`.
		Route::CallHierarchy => {
			let URI_Raw = M!(Params |> Key("uri") |> Texted |> Or(""));

			let Line = M!(
				Params
					|> Key("position")
					|> Child("line")
					|> Numbered
					|> Default
			);

			let Char = M!(
				Params
					|> Key("position")
					|> Child("character")
					|> Numbered
					|> Default
			);

			match Url::parse(URI_Raw) {
				Ok(DocURI) => {
					let Position = Position::Struct {
						LineNumber:Line as u32,

						Column:Char as u32,
					};

					match Environment
						.PrepareCallHierarchy(DocURI, Position)
						.await
					{
						Ok(Result) => FileSystem::Ok::Fn(RequestID, &Result),

						Err(Error) => {
							FileSystem::Err::Fn(
								RequestID,
								-32000,
								format!("prepareCallHierarchy: {}", Error),
							)
						},
					}
				},

				Err(_) => {
					FileSystem::Ok::Fn(
						RequestID,
						&serde_json::Value::Array(Vec::new()),
					)
				},
			}
		},

		Route::TypeHierarchy => {
			let URI_Raw = M!(Params |> Key("uri") |> Texted |> Or(""));

			let Line = M!(
				Params
					|> Key("position")
					|> Child("line")
					|> Numbered
					|> Default
			);

			let Char = M!(
				Params
					|> Key("position")
					|> Child("character")
					|> Numbered
					|> Default
			);

			match Url::parse(URI_Raw) {
				Ok(DocURI) => {
					let Position = Position::Struct {
						LineNumber:Line as u32,

						Column:Char as u32,
					};

					match Environment
						.PrepareTypeHierarchy(DocURI, Position)
						.await
					{
						Ok(Result) => FileSystem::Ok::Fn(RequestID, &Result),

						Err(Error) => {
							FileSystem::Err::Fn(
								RequestID,
								-32000,
								format!("prepareTypeHierarchy: {}", Error),
							)
						},
					}
				},

				Err(_) => {
					FileSystem::Ok::Fn(
						RequestID,
						&serde_json::Value::Array(Vec::new()),
					)
				},
			}
		},
	};

	Ok(Reply)
}

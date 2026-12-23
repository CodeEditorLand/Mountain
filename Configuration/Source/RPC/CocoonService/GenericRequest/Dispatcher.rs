//! # LibraryMountain::RPC::CocoonService::GenericRequest::Dispatcher
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<GenericResponse>, Status>`:
//!   parses `parameter` as JSON (empty or invalid becomes `null`), resolves
//!   `method` through the lazy `Routes` table to a `Route`, and dispatches one
//!   `match` arm to the owning atom.
//! - `MUST` route aliases to the same `Route` variant as their canonical method
//!   name.
//! - `MUST` try the explicit `Routes` table first; an explicit route always
//!   wins over the fallback.
//! - Falls back for a method outside `Routes` through `Passthrough::Fn`, which
//!   dispatches through `Track::SideCarRequest::DispatchSideCarRequest` and
//!   returns the effect's JSON result. A Track failure with `"Unknown method:
//!   ..."` becomes `FileSystem::Err::Fn` code `-32601` and `"Method '<method>'
//!   not found"`; any other Track failure becomes code `-32000` with the Track
//!   error text (mechanism: `match` on `Result`).
//! - `MUST NOT` silently answer `null` for an unresolved method (mechanism:
//!   both the explicit and fallback paths end in `Ok` or `Err`).
//! - Routes MainThread provider-boundary methods (`registerUriHandler`,
//!   `unregisterUriHandler`) to `Providers::Acknowledge`, which logs and
//!   replies `{ "success": true }`; `asExternalUri` resolves through
//!   `Providers::AsExternalUri`; `MainThreadDecorationsShape.onDidChange` and
//!   its bare Relay spelling `onDidChange` are forwarded to Sky as
//!   `sky://decorations/changed` and acknowledged through
//!   `Providers::DecorationsChanged`.
//! - Routes `registerTaskProvider`, `unregisterTaskProvider` and their
//!   `MainThreadTaskShape.*` spellings to `Providers::TaskProvider`, which
//!   stores or removes the extHost provider handle and task type in
//!   `ApplicationState.Feature.Tasks` before acknowledging.
//! - Decoration and text-document-content provider registrations and
//!   unregistrations are routed to `ProviderBoundary`, which stores or removes
//!   the extHost handle through
//!   `GenericNotification::LanguageProviders::Dispatch::HandleProviderBoundary`
//!   before acknowledging; `ProviderAcknowledge` remains for URI handlers and
//!   other state-free boundaries.
//! - `MUST` route `registerFileSystemProvider`,
//!   `MainThreadFileSystemShape.registerFileSystemProvider`,
//!   `unregisterProvider`, `unregisterFileSystemProvider` and
//!   `MainThreadFileSystemShape.unregisterProvider` to
//!   `FileSystem::RegisterProvider` / `FileSystem::UnregisterProvider`, which
//!   persist/remove the scheme → provider entry in
//!   `Environment::FileSystemProvider::Registry` instead of merely
//!   acknowledging (mechanism: `Route::RegisterFileSystemProvider` /
//!   `Route::UnregisterFileSystemProvider`).
//! - A bare `unregisterProvider` payload that is a single positional string or
//!   `{ vendor }` naming a registered language-model vendor removes that
//!   provider from `ApplicationState.Feature.MainThread.LanguageModels` and
//!   calls `MainThreadLanguageModels::RefreshChatModelSetForEnvironment`,
//!   which sends `ExtHostChatProvider$onChatModelsChange` only when the
//!   remaining model-id set changed, replying `{ removed: true, success: true }`;
//!   every other payload falls through to
//!   `FileSystem::UnregisterProvider` (the shared wire name is disambiguated by
//!   payload shape).
//! - Refuses a failed file-system, command, secret or workspace call: returns
//!   an error frame via `FileSystem::Err::Fn` (mechanism: `match` on `Result`).
//!
//! ## Limits
//!
//! - Always returns `Ok`; no arm produces `Err(Status)`.
//! - Invalid or empty `parameter` bytes silently become JSON `null`.
//! - Call/type hierarchy with an unparseable `uri` returns an empty array.
//! - The fallback only reaches methods claimed by `EffectClaims`; a method no
//!   Track domain claims is reported as `-32601`, even if a domain could
//!   theoretically handle it.
//! - The fallback races the Track effect against the request's
//!   `CancelOperation` token; cancelling answers `-32000` `"Request '<method>'
//!   cancelled"` and drops the effect future. Explicit routes do not register
//!   that token and still run to completion.
//! - The fallback does not normalise MainThread argument names beyond the SCM
//!   bare-name rewrite owned by `Passthrough`.
//! - Provider-boundary acknowledgements other than the file-system,
//!   decoration, text-document-content and task-provider routes do not persist
//!   provider state; the registry for URI handlers lives on the extension-host
//!   side. File-system providers are recorded in Mountain's
//!   `Registry` so non-`file` `fs.*`/`FileSystem.*` operations can be
//!   forwarded to `ExtHostFileSystem`; decoration and text-document-content
//!   handles are recorded in `ProviderRegistration` so their reverse calls
//!   carry the handle the extHost registered.
//! - The bare `unregisterProvider` language-model branch treats a positional
//!   string as a vendor only when it matches a registered vendor; a
//!   file-system scheme that happens to equal a registered language-model
//!   vendor would be removed as a language-model provider instead of a
//!   file-system registration.
//!
//! Because: the generic `process_mountain_request` endpoint multiplexes many
//! Cocoon methods over one generic envelope.

use std::collections::HashMap;

use once_cell::sync::Lazy;
use serde_json::{Value, json};
use tonic::{Request, Response, Status};
use url::Url;
use Common::{
	LanguageFeature::{DTO::Position, Registry::Trait as _},
	UserInterface::DTO::Severity,
};
use Vine::Generated::{GenericRequest as GenericRequestMsg, GenericResponse};

use super::{
	Commands,
	FileSystem,
	Passthrough,
	Providers,
	Secrets,
	WindowDialogs,
};
use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Dispatch target for one generic-request method name (aliases share a
/// variant).
#[derive(Clone, Copy)]
enum Route {
	/// Read a file by path (`fs.readFile`, `File_Read`).
	FsReadFile,

	/// Write a file by path (`fs.writeFile`, `File_Write`).
	FsWriteFile,

	/// Stat a path (`fs.stat`, `File_Stat`).
	FsStat,

	/// List a directory with types (`fs.listDir`, `fs.readdir`,
	/// `File_Readdir`).
	FsReaddir,

	/// Create a directory tree (`fs.createDir`, `File_Mkdir`).
	FsCreateDir,

	/// Delete a file or directory tree (`fs.delete`, `File_Delete`).
	FsDelete,

	/// Rename or move a path (`fs.rename`, `File_Move`).
	FsRename,

	/// Execute a registered command via `Commands::Execute`.
	CommandsExecute,

	/// Execute a registered command via `Commands::ExecuteCommand`.
	ExecuteCommand,

	/// Unregister a command via `Commands::UnregisterCommand`.
	UnregisterCommand,

	/// Register a command via `Commands::RegisterCommand`.
	RegisterCommand,

	/// List registered commands via `Commands::GetCommands`.
	GetCommands,

	/// Show an open-file dialog.
	ShowOpenDialog,

	/// Show a save-file dialog.
	ShowSaveDialog,

	/// Show a text-input dialog.
	ShowInputBox,

	/// Open a URL through the native shell.
	OpenExternal,

	/// Show a document in the editor.
	ShowTextDocument,

	/// Show an information message.
	ShowInformation,

	/// Show a warning message.
	ShowWarning,

	/// Show an error message.
	ShowError,

	/// Show a message with an explicit severity via `ShowMessageRequest`.
	ShowMessage,

	/// Create a status-bar item.
	CreateStatusBarItem,

	/// Set a status-bar item's text.
	SetStatusBarText,

	/// Create a webview panel.
	CreateWebviewPanel,

	/// Set a webview panel's HTML.
	SetWebviewHTML,

	/// Find files in the workspace.
	FindFiles,

	/// Search text in workspace files.
	FindTextInFiles,

	/// Open a document.
	OpenDocument,

	/// Save all open documents.
	SaveAll,

	/// Apply a workspace edit.
	ApplyEdit,

	/// Read a secret.
	GetSecret,

	/// Store a secret.
	StoreSecret,

	/// Delete a secret.
	DeleteSecret,

	/// Read a MainThread password.
	GetPassword,

	/// Store a MainThread password.
	SetPassword,

	/// Delete a MainThread password.
	DeletePassword,

	/// Read a file by URI.
	ReadFileURI,

	/// Write a file by URI.
	WriteFileURI,

	/// Stat a path by URI.
	StatURI,

	/// List a directory by URI.
	ReaddirURI,

	/// Copy a file or directory.
	Copy,

	/// Prepare a call-hierarchy root.
	CallHierarchy,

	/// Prepare a type-hierarchy root.
	TypeHierarchy,

	/// Acknowledge a MainThread provider registration or unregistration.
	ProviderAcknowledge,

	/// Store or remove an extHost task provider handle and task type.
	TaskProvider,

	/// Persist or remove a decoration/text-document-content provider handle and
	/// acknowledge the boundary call.
	ProviderBoundary,

	/// Record an extension file-system provider registration.
	RegisterFileSystemProvider,

	/// Remove an extension file-system provider registration.
	UnregisterFileSystemProvider,

	/// Resolve a MainThread external URI to `UriComponents`.
	AsExternalUri,

	/// Acknowledge a MainThread decoration change notification.
	DecorationsChanged,
}

/// Lazy method-name and alias table mapping wire names to `Route` variants.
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
		("registerCommand", Route::RegisterCommand),
		("getCommands", Route::GetCommands),
		// ---- Window dialogs (Window.ts method names) ----
		("UserInterface.ShowOpenDialog", Route::ShowOpenDialog),
		("UserInterface.ShowSaveDialog", Route::ShowSaveDialog),
		("UserInterface.ShowInputBox", Route::ShowInputBox),
		("showOpenDialog", Route::ShowOpenDialog),
		("showSaveDialog", Route::ShowSaveDialog),
		("showInputBox", Route::ShowInputBox),
		// ---- Messages (MainThread and VSCodeAPI aliases) ----
		("showMessage", Route::ShowMessage),
		("UserInterface.ShowMessage", Route::ShowMessage),
		("showInformationMessage", Route::ShowInformation),
		("showWarningMessage", Route::ShowWarning),
		("showErrorMessage", Route::ShowError),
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
		("setHtml", Route::SetWebviewHTML),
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
		// ---- MainThread SecretState names ----
		("getPassword", Route::GetPassword),
		("setPassword", Route::SetPassword),
		("deletePassword", Route::DeletePassword),
		// ---- FS aliases (Cocoon MountaingRPCClient uses different key names)
		("readFile", Route::ReadFileURI),
		("writeFile", Route::WriteFileURI),
		("stat", Route::StatURI),
		("readdir", Route::ReaddirURI),
		("createDirectory", Route::FsCreateDir),
		("mkdir", Route::FsCreateDir),
		("fs.mkdir", Route::FsCreateDir),
		("delete", Route::FsDelete),
		("rename", Route::FsRename),
		("copy", Route::Copy),
		("fs.copy", Route::Copy),
		// ---- MainThread provider boundaries ----
		("registerUriHandler", Route::ProviderAcknowledge),
		("unregisterUriHandler", Route::ProviderAcknowledge),
		("MainThreadUrlsShape.registerUriHandler", Route::ProviderAcknowledge),
		(
			"MainThreadUrlsShape.unregisterUriHandler",
			Route::ProviderAcknowledge,
		),
		("registerFileDecorationProvider", Route::ProviderBoundary),
		("registerDecorationProvider", Route::ProviderBoundary),
		("unregisterDecorationProvider", Route::ProviderBoundary),
		("unregisterFileDecorationProvider", Route::ProviderBoundary),
		(
			"MainThreadDecorationsShape.registerDecorationProvider",
			Route::ProviderBoundary,
		),
		(
			"MainThreadDecorationsShape.unregisterDecorationProvider",
			Route::ProviderBoundary,
		),
		("registerTextDocumentContentProvider", Route::ProviderBoundary),
		("unregisterTextDocumentContentProvider", Route::ProviderBoundary),
		("registerTextContentProvider", Route::ProviderBoundary),
		("unregisterTextContentProvider", Route::ProviderBoundary),
		(
			"MainThreadDocumentContentProvidersShape.registerTextContentProvider",
			Route::ProviderBoundary,
		),
		(
			"MainThreadDocumentContentProvidersShape.unregisterTextContentProvider",
			Route::ProviderBoundary,
		),
		("registerTaskProvider", Route::TaskProvider),
		("unregisterTaskProvider", Route::TaskProvider),
		(
			"MainThreadTaskShape.registerTaskProvider",
			Route::TaskProvider,
		),
		(
			"MainThreadTaskShape.unregisterTaskProvider",
			Route::TaskProvider,
		),
		("registerFileSystemProvider", Route::RegisterFileSystemProvider),
		("unregisterProvider", Route::UnregisterFileSystemProvider),
		("unregisterFileSystemProvider", Route::UnregisterFileSystemProvider),
		(
			"MainThreadLanguageModelsShape.unregisterProvider",
			Route::UnregisterFileSystemProvider,
		),
		(
			"MainThreadFileSystemShape.registerFileSystemProvider",
			Route::RegisterFileSystemProvider,
		),
		(
			"MainThreadFileSystemShape.unregisterProvider",
			Route::UnregisterFileSystemProvider,
		),
		// ---- MainThread decoration change and external URI ----
		("MainThreadDecorationsShape.onDidChange", Route::DecorationsChanged),
		// Relay strips the `$` from MainThreadDecorationsShape.$onDidChange
		// and `onDidChange` is not one of the ambiguous names, so the wire
		// arrives bare. Route it to the same decoration-change forwarder.
		("onDidChange", Route::DecorationsChanged),
		("asExternalUri", Route::AsExternalUri),
		("MainThreadWindowShape.asExternalUri", Route::AsExternalUri),
		// ---- Call Hierarchy / Type Hierarchy ----
		("$provideCallHierarchyItems", Route::CallHierarchy),
		("prepareCallHierarchy", Route::CallHierarchy),
		("$provideTypeHierarchyItems", Route::TypeHierarchy),
		("prepareTypeHierarchy", Route::TypeHierarchy),
	])
});

/// Dispatch one `GenericRequest` by method name to its handler atom.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	request:Request<GenericRequestMsg>,
) -> Result<Response<GenericResponse>, Status> {
	let Request = request.into_inner();

	let RequestID = Request.request_identifier;

	#[cfg(feature = "Telemetry")]
	let RequestStart = crate::Diagnostics::NowNano();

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

	let Environment = &Service.Environment;

	let Route = match Routes.get(Request.method.as_str()) {
		Some(Route) => *Route,

		None => {
			dev_log!(
				"cocoon",
				"[CocoonService] generic method '{}' not in explicit routes; \
				 trying Track passthrough",
				Request.method
			);

			// Register the request id in the same `ActiveOperations` map
			// `CancelOperation` fires, and race the Track passthrough against
			// its token so a cancel answers promptly (and drops the in-flight
			// effect) instead of running to completion.
			let Cancellation = Service.RegisterOperation(RequestID).await;

			let Fallback = tokio::select! {
				_ = Cancellation.cancelled() => {
					dev_log!(
						"cocoon",
						"[CocoonService] generic passthrough '{}' id={} \
						 cancelled",
						Request.method,
						RequestID
					);

					super::FileSystem::Err::Fn(
						RequestID,
						-32000,
						format!("Request '{}' cancelled", Request.method),
					)
				},

				Response = Passthrough::Fn(
					RequestID,
					&Request.method,
					Params,
					Environment,
				) => Response,
			};

			Service.UnregisterOperation(RequestID).await;

			crate::otel_span!(
				"mountain:exthost:request",
				RequestStart,
				&[
					("exthost.method", Request.method.as_str()),
					("exthost.outcome", "passthrough"),
				]
			);

			return Ok(Fallback);
		},
	};

	let Response = Ok(match Route {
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

		Route::RegisterCommand => {
			Commands::RegisterCommand::Fn(RequestID, Params, Environment).await
		},

		Route::GetCommands => {
			Commands::GetCommands::Fn(RequestID, Environment).await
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
				.await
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

		Route::ShowMessage => {
			WindowDialogs::ShowMessageRequest::Fn(
				RequestID,
				Params,
				Environment,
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

		Route::GetPassword => {
			Secrets::GetPassword::Fn(RequestID, Params, Environment).await
		},

		Route::SetPassword => {
			Secrets::SetPassword::Fn(RequestID, Params, Environment).await
		},

		Route::DeletePassword => {
			Secrets::DeletePassword::Fn(RequestID, Params, Environment).await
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

		Route::Copy => {
			FileSystem::Copy::Fn(RequestID, Params, Environment).await
		},

		// `findFiles` / `findTextInFiles` are called by Cocoon's
		// `workspace.findFiles()` / `workspace.findTextInFiles()`
		// API shims. Delegate to the real trait implementations
		// (`WorkspaceProvider::FindFilesInWorkSpace`,
		// `SearchProvider::TextSearch`) which use `ignore::WalkBuilder`
		// + `grep-searcher` - respecting `.gitignore`, doing parallel
		// walks, and producing properly-constructed `Url` results.
		Route::FindFiles => {
			use Common::{Workspace, Workspace::Provider::Trait as _};

			match Environment
				.FindFilesInWorkSpace(
					M!(Alias_Valued(
						Params,
						"pattern",
						"include",
						serde_json::Value::String("**".into())
					)),
					M!(
						Params
							|> Key("exclude")
							|> Clone
							|> Filtered(|V| !V.is_null())
					),
					M!(Params |> Key("maxResults") |> Numbered |> Map(|N| N as usize)),
					M!(Params |> Key("useIgnoreFiles") |> Flagged |> Or(true)),
					M!(Params |> Key("followSymlinks") |> Flagged |> Or(false)),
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
			use Common::{Search, Search::Trait as _};

			// VS Code's `workspace.findTextInFiles` takes a
			// `TextSearchQuery` in field `pattern` (or passed flat
			// at the top level). Accept both shapes.

			match Environment
				.TextSearch(
					match M!(Params |> Key("pattern") |> Clone) {
				Some(V) if V.is_object() => V,

				Some(V) if V.is_string() => {
					json!({
						"isCaseSensitive": M!(Params |> Key("isCaseSensitive") |> Flagged |> Or(false)),
						"isRegExp": M!(Params |> Key("isRegExp") |> Flagged |> Or(false)),
						"isWordMatch": M!(Params |> Key("isWordMatch") |> Flagged |> Or(false)),
						"pattern": V.as_str().unwrap_or(""),
					})
				},

				_ => Params.clone(),
			},

					M!(Params |> Key("options") |> Clone |> Null),
				)
				.await
			{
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
					match Environment
						.PrepareCallHierarchy(
							DocURI,
							Position::Struct {
								Column:Char as u32,

								LineNumber:Line as u32,
							},
						)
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
					match Environment
						.PrepareTypeHierarchy(
							DocURI,
							Position::Struct {
								Column:Char as u32,

								LineNumber:Line as u32,
							},
						)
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

		Route::ProviderAcknowledge => {
			Providers::Acknowledge::Fn(
				RequestID,
				&Request.method,
				Params,
				Environment,
			)
		},

		Route::TaskProvider => {
			Providers::TaskProvider::Fn(
				RequestID,
				&Request.method,
				Params,
				Environment,
			)
		},

		Route::ProviderBoundary => {
			let Recognised =
				crate::RPC::CocoonService::GenericNotification::LanguageProviders::Dispatch::HandleProviderBoundary(
					&Request.method,
					&Params,
					Environment,
				);

			if !Recognised {
				dev_log!(
					"cocoon",
					"warn: [CocoonService] provider boundary method '{}' was \
					 not recognised for handle storage",
					Request.method
				);
			}

			Providers::Acknowledge::Fn(
				RequestID,
				&Request.method,
				Params,
				Environment,
			)
		},

		Route::RegisterFileSystemProvider => {
			FileSystem::RegisterProvider::Fn(RequestID, Params)
		},

		Route::UnregisterFileSystemProvider => {
			// The bare `unregisterProvider` wire name is shared by several
			// MainThread shapes. A positional string (or `{ vendor }`) names a
			// language-model provider vendor rather than a file-system
			// handle/scheme; remove it from the language-model registry and
			// notify the ext host so `vscode.lm.onDidChangeChatModels` fires.
			let Vendor = match &Params {
				Value::Array(Items) if Items.len() == 1 => {
					Items[0].as_str().map(str::to_string)
				},

				Value::Object(Object) => Object
					.get("vendor")
					.and_then(Value::as_str)
					.map(str::to_string),

				_ => None,
			};

			let RemovedModel = match Vendor {
				Some(Vendor) => {
					let State = &Environment
						.ApplicationState
						.Feature
						.MainThread
						.LanguageModels;

					if State.Providers.Contains(&Vendor) {
						State.Providers.Remove(&Vendor);

						// Deduplicate by the model-id set: only notify the ext
						// host when the remaining vendors' model identifiers
						// differ from the last announced set.
						crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadLanguageModels::RefreshChatModelSetForEnvironment(
							Environment,
						)
						.await;

						true
					} else {
						false
					}
				},

				None => false,
			};

			if RemovedModel {
				FileSystem::Ok::Fn(
					RequestID,
					&json!({ "removed": true, "success": true }),
				)
			} else {
				FileSystem::UnregisterProvider::Fn(
					RequestID,
					Params,
					Environment,
				)
			}
		},

		Route::AsExternalUri => {
			Providers::AsExternalUri::Fn(RequestID, Params, Environment).await
		},

		Route::DecorationsChanged => {
			Providers::DecorationsChanged::Fn(RequestID, Params, Environment)
		},
	});

	crate::otel_span!(
		"mountain:exthost:request",
		RequestStart,
		&[
			("exthost.method", Request.method.as_str()),
			("exthost.outcome", if Response.is_ok() { "ok" } else { "err" }),
		]
	);

	Response
}

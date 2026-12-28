//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Dispatcher
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<GenericResponse>, Status>`:
//!   parses `parameter` as JSON through `Hosted::Boundary::Decode` (empty,
//!   non-UTF-8, malformed or boundary-rejected becomes `null`), resolves
//!   `method` through the lazy `Routes` table to a `Route`, and dispatches one
//!   `match` arm to the owning atom.
//! - `MUST` route aliases to the same `Route` variant as their canonical method
//!   name.
//! - `MUST` try the explicit `Routes` table first; an explicit route always
//!   wins over the fallback.
//! - Falls back for a method outside `Routes` through `Passthrough::Fn`, which
//!   dispatches through `Track::SideCarRequest::Fn` and returns the effect's
//!   JSON result. A Track failure with `"Unknown method: ..."` becomes
//!   `FileSystem::Err::Fn` code `-32601` and `"Method '<method>' not found"`;
//!   any other Track failure becomes code `-32000` with the Track error text
//!   (mechanism: `match` on `Result`).
//! - `MUST NOT` silently answer `null` for an unresolved method (mechanism:
//!   both the explicit and fallback paths end in `Ok` or `Err`).
//! - Routes MainThread provider-boundary methods (`registerUriHandler`,
//!   `unregisterUriHandler`) to `Providers::Acknowledge`, which logs and
//!   replies `{ "success": true }`; `asExternalUri` resolves through
//!   `Providers::AsExternalURI`; `MainThreadDecorationsShape.onDidChange` and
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
//!   calls
//!   `MainThread::Families::MainThreadLanguageModels::RefreshChatModelSetForEnvironment::Fn`,
//!   which sends `ExtHostChatProvider$onChatModelsChange` only when the remaining
//!   model-id set changed, replying `{ removed: true, success: true }`; every
//!   other payload falls through to `FileSystem::UnregisterProvider` (the
//!   shared wire name is disambiguated by payload shape).
//! - Routes `computeFullSyntaxHighlighting` and `tokensAtPosition` (with the
//!   `$`-prefixed and `MainThreadLanguagesShape.*` aliases) to
//!   `Languages::ComputeFullSyntaxHighlighting` and
//!   `Languages::TokensAtPosition`, which await Sky's round-trip to the
//!   upstream workbench `MainThreadLanguages`; they are explicit routes because
//!   the Track `Languages` domain does not claim tokenization.
//! - Refuses a failed file-system, command, secret or workspace call: returns
//!   an error frame via `FileSystem::Err::Fn` (mechanism: `match` on `Result`).
//! - Under `ReactorRPC`, every finished request is observed through
//!   `ReactorRPC::Request::Finish` / `FinishResult`: existing structured
//!   `-32601`/`-32000` frames are preserved, a silent null/empty success for an
//!   unknown or generated-gap method becomes a structured error, and the
//!   outcome is recorded in the bounded request ledger and gap ring. The
//!   `ReactorRPC` layer never delegates an inbound method back to Cocoon.
//!
//! ## Limits
//!
//! - Always returns `Ok`; no arm produces `Err(Status)`.
//! - Invalid, non-UTF-8, boundary-rejected or empty `parameter` bytes silently
//!   become JSON `null` (explicit typed default policy).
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
//! - Provider-boundary acknowledgements other than the file-system, decoration,
//!   text-document-content and task-provider routes do not persist provider
//!   state; the registry for URI handlers lives on the extension-host side.
//!   File-system providers are recorded in Mountain's `Registry` so non-`file`
//!   `fs.*`/`FileSystem.*` operations can be forwarded to `ExtHostFileSystem`;
//!   decoration and text-document-content handles are recorded in
//!   `ProviderRegistration` so their reverse calls carry the handle the extHost
//!   registered.
//! - The bare `unregisterProvider` language-model branch treats a positional
//!   string as a vendor only when it matches a registered vendor; a file-system
//!   scheme that happens to equal a registered language-model vendor would be
//!   removed as a language-model provider instead of a file-system
//!   registration.
//! - The `ReactorRPC` observation hook is opt-in: without the feature the
//!   dispatcher keeps its existing responses and records nothing.
//!
//! Because: the generic `process_mountain_request` endpoint multiplexes many
//! Cocoon methods over one generic envelope.

mod Route;

mod Routes;

/// Dispatch one `GenericRequest` by method name to its handler atom.
pub async fn Fn(
	Service:&Struct,

	request:Request<GenericRequestMsg>,
) -> Result<Response<GenericResponse>, Status> {

	let Request = request.into_inner();

	let RequestID = Request.request_identifier;

	#[cfg(feature = "Telemetry")]
	let RequestStart = crate::Diagnostics::NowNano::Fn();

	dev_log!(
		"cocoon",

		"[CocoonService] generic request: method={} id={}",

		Request.method,

		RequestID
	);

	// Deserialise the generic parameter bytes through the shared boundary
	// runtime; empty, non-UTF-8, malformed or boundary-rejected payloads keep
	// the explicit typed default `null`.
	let Params:serde_json::Value = if Request.parameter.is_empty() {
		serde_json::Value::Null
	} else {
		let Limit = Hosted::Boundary::Limit::Default::Fn();

		std::str::from_utf8(&Request.parameter)
			.ok()
			.and_then(|Text| Hosted::Boundary::Decode::Fn(Text, &Limit).ok())
			.unwrap_or(serde_json::Value::Null)
	};

	let Environment = &Service.Environment;

	let Route = match Routes::Const.get(Request.method.as_str()) {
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
				Common::Generated::TelemetrySchema::Event::MountainExtHostRequest.Id(),

				RequestStart,

				&[
					(
						Common::Generated::TelemetrySchema::OTelAttributes::ExtHostMethod,

						Request.method.as_str()
					),

					(
						Common::Generated::TelemetrySchema::OTelAttributes::ExtHostOutcome,

						"passthrough"
					),
				]
			);

			#[cfg(feature = "ReactorRPC")]
			let Fallback = crate::RPC::ReactorRPC::Request::Finish(
				&Request.method,

				false,

				Fallback,
			);

			return Ok(Fallback);
		},
	};

	let Response = Ok(match Route {
		Enum::FSReadFile => FileSystem::ReadFile::Fn(RequestID, Params).await,

		Enum::FSWriteFile => {
			FileSystem::WriteFile::Fn(RequestID, Params, Environment).await
		},

		Enum::FSStat => FileSystem::Stat::Fn(RequestID, Params).await,

		Enum::FSReaddir => FileSystem::Readdir::Fn(RequestID, Params).await,

		Enum::FSCreateDir => {
			FileSystem::CreateDir::Fn(RequestID, Params, Environment).await
		},

		Enum::FSDelete => {
			FileSystem::Delete::Fn(RequestID, Params, Environment).await
		},

		Enum::FSRename => {
			FileSystem::Rename::Fn(RequestID, Params, Environment).await
		},

		Enum::CommandsExecute => {
			Commands::Execute::Fn(RequestID, Params, Environment).await
		},

		Enum::ExecuteCommand => {
			Commands::ExecuteCommand::Fn(RequestID, Params, Environment).await
		},

		Enum::UnregisterCommand => {
			Commands::UnregisterCommand::Fn(RequestID, Params, Environment)
				.await
		},

		Enum::RegisterCommand => {
			Commands::RegisterCommand::Fn(RequestID, Params, Environment).await
		},

		Enum::GetCommands => {
			Commands::GetCommands::Fn(RequestID, Environment).await
		},

		Enum::ShowOpenDialog => {
			WindowDialogs::ShowOpenDialog::Fn(RequestID, Params, Environment)
				.await
		},

		Enum::ShowSaveDialog => {
			WindowDialogs::ShowSaveDialog::Fn(RequestID, Params, Environment)
				.await
		},

		Enum::ShowInputBox => {
			WindowDialogs::ShowInputBox::Fn(RequestID, Params, Environment)
				.await
		},

		Enum::OpenExternal => {
			WindowDialogs::OpenExternal::Fn(RequestID, Params, Environment)
		},

		Enum::ShowTextDocument => {
			WindowDialogs::ShowTextDocument::Fn(RequestID, Params, Environment)
				.await
		},

		Enum::ShowInformation => {
			WindowDialogs::ShowMessage::Fn(
				RequestID,

				Params,

				Environment,

				Severity::Enum::Info,
			)
			.await
		},

		Enum::ShowWarning => {
			WindowDialogs::ShowMessage::Fn(
				RequestID,

				Params,

				Environment,

				Severity::Enum::Warning,
			)
			.await
		},

		Enum::ShowError => {
			WindowDialogs::ShowMessage::Fn(
				RequestID,

				Params,

				Environment,

				Severity::Enum::Error,
			)
			.await
		},

		Enum::ShowMessage => {
			WindowDialogs::ShowMessageRequest::Fn(
				RequestID,

				Params,

				Environment,
			)
			.await
		},

		Enum::CreateStatusBarItem => {
			WindowDialogs::CreateStatusBarItem::Fn(
				RequestID,

				Params,

				Environment,
			)
		},

		Enum::SetStatusBarText => {
			WindowDialogs::SetStatusBarText::Fn(RequestID, Params, Environment)
		},

		Enum::CreateWebviewPanel => {
			WindowDialogs::CreateWebviewPanel::Fn(
				RequestID,

				Params,

				Environment,
			)
		},

		Enum::SetWebviewHTML => {
			WindowDialogs::SetWebviewHTML::Fn(RequestID, Params, Environment)
		},

		Enum::OpenDocument => {
			WindowDialogs::OpenDocument::Fn(RequestID, Params, Environment)
		},

		Enum::SaveAll => {
			WindowDialogs::SaveAll::Fn(RequestID, Params, Environment)
		},

		Enum::ApplyEdit => {
			WindowDialogs::ApplyEdit::Fn(RequestID, Params, Environment).await
		},

		Enum::GetSecret => {
			Secrets::Get::Fn(RequestID, Params, Environment).await
		},

		Enum::StoreSecret => {
			Secrets::Store::Fn(RequestID, Params, Environment).await
		},

		Enum::DeleteSecret => {
			Secrets::Delete::Fn(RequestID, Params, Environment).await
		},

		Enum::GetPassword => {
			Secrets::GetPassword::Fn(RequestID, Params, Environment).await
		},

		Enum::SetPassword => {
			Secrets::SetPassword::Fn(RequestID, Params, Environment).await
		},

		Enum::DeletePassword => {
			Secrets::DeletePassword::Fn(RequestID, Params, Environment).await
		},

		Enum::ReadFileURI => {
			FileSystem::ReadFileURI::Fn(RequestID, Params).await
		},

		Enum::WriteFileURI => {
			FileSystem::WriteFileURI::Fn(RequestID, Params, Environment).await
		},

		Enum::StatURI => FileSystem::StatURI::Fn(RequestID, Params).await,

		Enum::ReaddirURI => FileSystem::ReaddirURI::Fn(RequestID, Params).await,

		Enum::Copy => {
			FileSystem::Copy::Fn(RequestID, Params, Environment).await
		},

		// `findFiles` / `findTextInFiles` are called by Cocoon's
		// `workspace.findFiles()` / `workspace.findTextInFiles()`
		// API shims. Delegate to the real trait implementations
		// (`WorkspaceProvider::FindFilesInWorkSpace`,
		// `SearchProvider::TextSearch`) which use `ignore::WalkBuilder`
		// + `grep-searcher` - respecting `.gitignore`, doing parallel
		// walks, and producing properly-constructed `URL` results.
		Enum::FindFiles => {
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

		Enum::FindTextInFiles => {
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
		Enum::CallHierarchy => {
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

		Enum::TypeHierarchy => {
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

		Enum::ProviderAcknowledge => {
			Providers::Acknowledge::Fn(
				RequestID,

				&Request.method,

				Params,

				Environment,
			)
		},

		#[cfg(not(feature = "ReactorTasks"))]
		Enum::TaskProvider => {
			Providers::TaskProvider::Fn(
				RequestID,

				&Request.method,

				Params,

				Environment,
			)
		},

		#[cfg(feature = "ReactorTasks")]
		Enum::TaskProvider => {
			Providers::TaskProvider::Fn(
				RequestID,

				&Request.method,

				Params,

				Environment,
			)
			.await
		},

		Enum::ProviderBoundary => {
			if !crate::RPC::CocoonService::Protocol::GenericNotification::LanguageProviders::Dispatch::HandleProviderBoundary::Fn(
					&Request.method,

					&Params,

					Environment,
				) {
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

		Enum::RegisterFileSystemProvider => {
			FileSystem::RegisterProvider::Fn(RequestID, Params)
		},

		Enum::UnregisterFileSystemProvider => {
			// The bare `unregisterProvider` wire name is shared by several
			// MainThread shapes. A positional string (or `{ vendor }`) names a
			// language-model provider vendor rather than a file-system
			// handle/scheme; remove it from the language-model registry and
			// notify the ext host so `vscode.lm.onDidChangeChatModels` fires.
			let Vendor = match &Params {
				Value::Array(Items) if Items.len() == 1 => {
					Items[0].as_str().map(str::to_string)
				},

				Value::Object(Object) => {
					Object
						.get("vendor")
						.and_then(Value::as_str)
						.map(str::to_string)
				},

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
						crate::MainThreadWrite!(
							State.Providers,

							Remove(&Vendor)
						);

						// Deduplicate by the model-id set: only notify the ext
						// host when the remaining vendors' model identifiers
						// differ from the last announced set.
						crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::RefreshChatModelSetForEnvironment::Fn(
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

		Enum::AsExternalURI => {
			Providers::AsExternalURI::Resolution::Fn::Fn(
				RequestID,

				Params,

				Environment,
			)
			.await
		},

		Enum::DecorationsChanged => {
			Providers::DecorationsChanged::Fn(RequestID, Params, Environment)
		},

		Enum::ComputeFullSyntaxHighlighting => {
			Languages::ComputeFullSyntaxHighlighting::Fn(
				RequestID,

				Params,

				Environment,
			)
			.await
		},

		Enum::TokensAtPosition => {
			Languages::TokensAtPosition::Fn(RequestID, Params, Environment)
				.await
		},
	});

	crate::otel_span!(
		Common::Generated::TelemetrySchema::Event::MountainExtHostRequest.Id(),

		RequestStart,

		&[
			(
				Common::Generated::TelemetrySchema::OTelAttributes::ExtHostMethod,

				Request.method.as_str()
			),

			(
				Common::Generated::TelemetrySchema::OTelAttributes::ExtHostOutcome,

				if Response.is_ok() { "ok" } else { "err" }
			),
		]
	);

	#[cfg(feature = "ReactorRPC")]
	let Response = crate::RPC::ReactorRPC::Request::FinishResult(
		&Request.method,

		true,

		Response,
	);

	Response
}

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
	Languages,
	Passthrough,
	Providers,
	Secrets,
	WindowDialogs,
};

use crate::{RPC::CocoonService::Struct, dev_log};

use self::Route::Enum;

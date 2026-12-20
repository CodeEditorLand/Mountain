//! # Mountain::Track::Effect::CreateEffectForRequest::Workspace: workspace methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for `applyEdit`, `showTextDocument`,
//!   `$updateWorkspaceFolders`, `Workspace.RequestResourceTrust`,
//!   `Workspace.IsResourceTrusted`, `Workspace.Save`, `Workspace.SaveAs`,
//!   `saveAll` and `Workspace.SaveAll`.
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for a matched method and returns `None`
//!   otherwise.
//! - `applyEdit` round-trips through `sky://workspace/applyEdit` and refuses a
//!   Sky error by returning `Err(String)` (mechanism: `map_err`).
//! - `showTextDocument`, `Workspace.Save`, `Workspace.SaveAs` and `saveAll`
//!   return `null` or the input URI when Sky does not answer; they do not
//!   propagate Sky errors.
//! - `Workspace.RequestResourceTrust` and `Workspace.IsResourceTrusted` always
//!   return `{ "trusted": true }`.
//! - `Workspace.Save` fires `document.willSave` (1.5 s timeout) before
//!   `sky://workspace/save` and `$acceptModelSaved` afterwards.
//! - Refuses a method outside the list by returning `None` (mechanism: `match`
//!   in `Matches` and `CreateEffect`).
//!
//! ## Limits
//!
//! - Does not query OS resource trust; the trust methods are unconditional.
//! - Does not reach `window.revealRange`: `Matches` does not include it, so its
//!   `CreateEffect` arm is unreachable through the dispatcher.
//! - Does not fire `document.willSave` or `$acceptModelSaved` for
//!   `Workspace.SaveAs`.
//! - Does not return a full `TextEditor` from `showTextDocument`; Sky resolves
//!   with a `{ uri, viewColumn }` stub.
//! - Skips workspace folder additions with an unparseable URI or invalid DTO.
//!
//! Cohesive mechanism: `Matches` and `CreateEffect` form one `Try!` domain
//! arm.

/// Returns whether `MethodName` is a workspace method.
pub fn Matches(MethodName:&str) -> bool {

	match MethodName {
		"applyEdit"
		| "showTextDocument"
		| "$updateWorkspaceFolders"
		| "Workspace.RequestResourceTrust"
		| "Workspace.IsResourceTrusted"
		| "Workspace.Save"
		| "Workspace.SaveAs"
		| "saveAll"
		| "Workspace.SaveAll" => true,

		_ => false,
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::Runtime;

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			ArrayUnwrap,
			URIFromParams,
		},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Builds the effect for a workspace method, or returns `None` when
/// `MethodName` is not matched.
///
/// The returned effect resolves to the Sky reply, a fallback value or an
/// error string.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"applyEdit" => {
			effect!(run_time, {
				// Round-trip via Mountain's request/reply plumbing so the
				// extension's `await workspace.applyEdit(...)` resolves
				// after Sky applies or refuses the edit.
				let Payload = if Parameters.is_array() {
					M!(Parameters |> Key(0) |> Clone |> Null)
				} else {
					Parameters.clone()
				};

				crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					"sky://workspace/applyEdit",

					Payload,
				)
				.await
				.map_err(|Error| {
					dev_log!("ipc", "error: [applyEdit] Sky did not answer ({:?})", Error);

					Error.to_string()
				})
			})
		},

		"showTextDocument" => {
			// Pre-clone the payload so it can be moved into the async closure.
			let ShowDocumentPayload = if Parameters.is_array() {
				M!(Parameters |> Key(0) |> Clone |> Null)
			} else {
				Parameters.clone()
			};

			effect!(run_time, {
				// Same round-trip as applyEdit. Sky resolves with a thin
				// `{ uri, viewColumn }` stub rather than a full `TextEditor`;
				// extensions that chain editor ops may see undefined
				// properties.
				match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					"sky://window/showTextDocument",

					ShowDocumentPayload,
				)
				.await
				{
					Ok(Value) => Ok(Value),
					Err(Error) => {
						dev_log!(
							"ipc",

							"warn: [showTextDocument] Sky did not answer ({:?}); returning null",

							Error
						);

						Store::Discard::Ack(Store::Discard::Reason::New("Effect:Workspace"))
					},
				}
			})
		},

		// `editor.revealRange(range, revealType)` - scroll the Monaco editor to
		// bring a range into view. Extensions use this for go-to-definition
		// "reveal cursor", reference highlights, error navigation, etc.
		// Routes to Sky's ICodeEditorService so Monaco scrolls its viewport.
		"window.revealRange" => {
			effect!(run_time, {
				match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					"sky://editor/revealRange",

					Parameters,
				)
				.await
				{
					Ok(V) => Ok(V),
					Err(_) => Store::Discard::Ack(Store::Discard::Reason::New("Effect:Workspace")),
				}
			})
		},

		// Workspace-trust family. vscode.git's `Model.openRepository` calls
		// `await workspace.requestResourceTrust({uri, message})` and
		// `await workspace.isResourceTrusted(uri)` before constructing the
		// Repository. Returns an unconditional `true`; no per-OS trust query
		// is performed.
		"Workspace.RequestResourceTrust" | "Workspace.IsResourceTrusted" => {
			effect!(_run_time, { Ok(json!({ "trusted": true })) })
		},

		"$updateWorkspaceFolders" => {
			effect!(run_time, {
				let Payload = ArrayUnwrap(&Parameters);

				let Additions:Vec<(String, String)> = M!(Payload
					|> Key("additions")
					|> Listed
					|> Map(|Array| {
						Array
							.iter()
							.filter_map(|Entry| {
								let URI = M!(Entry
									|> Key("uri")
									|> Map(|U| U
										.get("value")
										.and_then(Value::as_str)
										.or_else(|| U.as_str())
										.map(str::to_string))
									|> Default)?;

								let Name =
									M!(Entry |> Key("name") |> Texted |> Or("") |> Genic);

								Some((URI, Name))
							})
							.collect()
					})
					|> Default);

				let Removals:Vec<String> = M!(Payload
					|> Key("removals")
					|> Listed
					|> Map(|Array| {
						Array
							.iter()
							.filter_map(|Entry| {
								M!(Entry
									|> Key("uri")
									|> Map(|U| U
										.get("value")
										.and_then(Value::as_str)
										.or_else(|| U.as_str())
										.map(str::to_string))
									|> Default)
							})
							.collect()
					})
					|> Default);

				let Workspace =
					&run_time.Environment.ApplicationState.Workspace;

				let mut Folders = Workspace.GetWorkSpaceFolders();

				Folders.retain(|F| !Removals.contains(&F.URI.to_string()));

				let Base = Folders.len();

				for (Index, (URIStr, Name)) in Additions.iter().enumerate() {
					match url::Url::parse(URIStr) {
						Ok(Url) => {
							let Folder = crate::ApplicationState::DTO::WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO::New(
								Url,

								Name.clone(),

								Base + Index,
							);

							match Folder {
								Ok(Dto) => {
									Folders.push(Dto);
								},

								Err(_) => {},
							}
						},

						Err(_) => {},
					}
				}

				crate::ApplicationState::State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify(
					Workspace, Folders,
				);

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Workspace",
				))
			})
		},

		// `workspace.save(uri)` - Cocoon's shim calls this when an extension
		// calls `vscode.workspace.save(uri)`. Route through Sky so the
		// workbench's `ITextFileService.save(uri)` can flush the dirty working
		// copy to disk. Returns the URI on success so the caller can confirm
		// the file was saved.
		"Workspace.Save" => {
			effect!(run_time, {
				let URIVal = URIFromParams(&Parameters);

				// Fire `document.willSave` to Cocoon BEFORE writing to disk.
				// This gives `onWillSaveTextDocument` listeners a chance to
				// apply last-minute edits (format-on-save, organize-imports,
				// trailing-whitespace strippers, etc.).
				// Fire-and-forget with a short grace period so slow listeners
				// don't stall the save for more than 1.5 s.
				let WillSavePayload = serde_json::json!({
					"uri": URIVal,
					"reason": 1, // TextDocumentSaveReason.Manual
				});

				let _ = tokio::time::timeout(
					std::time::Duration::from_millis(1500),

					crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),

						"document.willSave".to_string(),

						WillSavePayload,
					),
				)
				.await;

				let SaveResult = match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					"sky://workspace/save",

					URIVal.clone(),
				)
				.await
				{
					Ok(Result) => {
						if Result.is_null() {
							URIVal.clone()
						} else {
							Result
						}
					},
					Err(Error) => {
						dev_log!("ipc", "warn: [Workspace.Save] Sky did not answer ({:?}); ok", Error);

						URIVal.clone()
					},
				};

				// Notify Cocoon that the file was saved so
				// `onDidSaveTextDocument`
				// fires for extension-triggered saves (format-on-save, etc.).
				let _ = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),

					"$acceptModelSaved".to_string(),

					serde_json::json!({ "uri": URIVal }),
				)
				.await;

				Ok(SaveResult)
			})
		},

		// `workspace.saveAs(uri)` - sends `sky://workspace/saveAs` and returns
		// the Sky result, or the input URI when Sky returns null or errors.
		// Unlike `Workspace.Save`, it does not fire `document.willSave` or
		// `$acceptModelSaved`.
		"Workspace.SaveAs" => {
			effect!(run_time, {
				let URIVal = URIFromParams(&Parameters);

				match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					"sky://workspace/saveAs",

					URIVal.clone(),
				)
				.await
				{
					Ok(Result) => Ok(if Result.is_null() { URIVal } else { Result }),
					Err(_) => Ok(URIVal),
				}
			})
		},

		// `saveAll` - Cocoon's older API surface calls this from
		// `gRPC/Client.ts` when the workbench wants to flush all dirty working
		// copies. Routes to Sky's `sky://workspace/saveAll` handler which
		// delegates to VS Code's `ITextFileService.save({ saveReason: AutoSave
		// })` for all dirty models.
		"saveAll" | "Workspace.SaveAll" => {
			effect!(run_time, {
				match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					"sky://workspace/saveAll",

					serde_json::json!({}),
				)
				.await
				{
					Ok(Result) => Ok(Result),
					Err(Error) => {
						dev_log!("ipc", "warn: [saveAll] Sky did not answer ({:?}); ok", Error);

						Ok(serde_json::json!(null))
					},
				}
			})
		},

		_ => None,
	}
}

//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Workspace: workspace methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for `applyEdit`, `showTextDocument`,
//!   `window.showTextDocument`, `window.revealRange`,
//!   `$updateWorkspaceFolders`, `updateWorkspaceFolders`,
//!   `Workspace.UpdateWorkspaceFolders`, `getWorkspaceFolderLocations`,
//!   `Workspace.GetWorkspaceFolderLocations`, `Workspace.RequestResourceTrust`,
//!   `Workspace.IsResourceTrusted`, `requestResourceTrust`,
//!   `isResourceTrusted`, `Workspace.RequestWorkspaceTrust`,
//!   `requestWorkspaceTrust`, `Workspace.Save`, `Workspace.SaveAs`, `save`,
//!   `saveAll`, `Workspace.SaveAll`, the MainThread workspace methods
//!   `checkExists`, `loadCertificates`, `lookupAuthorization`,
//!   `lookupKerberosAuthorization`, `resolveProxy`, `resolveDecoding`,
//!   `resolveEncoding`, `validateDetectedEncoding` and the canonical-URI /
//!   edit-session-identity provider registrations.
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for a matched method and returns `None`
//!   otherwise.
//! - `applyEdit` round-trips through `sky://workspace/applyEdit` and refuses a
//!   Sky error by returning `Err(String)` (mechanism: `map_err`).
//! - `showTextDocument`, `Workspace.Save`, `Workspace.SaveAs` and `saveAll`
//!   return `null` or the input URI when Sky does not answer; they do not
//!   propagate Sky errors.
//! - `Workspace.RequestWorkspaceTrust` / `requestWorkspaceTrust` route through
//!   `Workspace::Provider::Trait::RequestWorkSpaceTrust` and return the
//!   boolean answer; `Workspace.RequestResourceTrust` / `requestResourceTrust`
//!   route through the same prompt and return `{ "trusted": <answer> }`;
//!   `Workspace.IsResourceTrusted` / `isResourceTrusted` route the parsed
//!   resource URI through `Workspace::Provider::Trait::IsResourceTrusted`
//!   (falling back to `IsWorkSpaceTrusted` when no URI is present) and return
//!   `{ "trusted": <answer> }` (the provider answers from workspace trust;
//!   no per-resource store).
//! - `Workspace.Save` fires `document.willSave` (1.5 s timeout) before
//!   `sky://workspace/save` and `$acceptModelSaved` afterwards.
//! - Refuses a method outside the list by returning `None` (mechanism: `match`
//!   in `Matches` and `CreateEffect`).
//!
//! ## Limits
//!
//! - Does not query OS resource trust or per-resource trust; the resource
//!   methods use the workspace trust answer.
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
	crate::EffectClaims::Claims("Workspace").contains(&MethodName)
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	FileSystem::Reader,
	Workspace::Provider::Trait as _,
};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			ArrayUnwrap,
			StringAt,
			StripFileURI,
			URIFromParams,
		},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Reads a URI-shaped value (bare string or `UriComponents` object) into a
/// parseable URL.
fn UrlFromValue(Value:&Value) -> Option<url::Url> {
	match Value {
		Value::String(Text) => url::Url::parse(Text).ok(),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)
			{
				return url::Url::parse(External).ok();
			}

			if let Some(Inner) = Object.get("value").and_then(Value::as_str) {
				return url::Url::parse(Inner).ok();
			}

			let Scheme = Object
				.get("scheme")
				.and_then(Value::as_str)
				.unwrap_or("file");

			let Authority = Object
				.get("authority")
				.and_then(Value::as_str)
				.unwrap_or("");

			let Path =
				Object.get("path").and_then(Value::as_str).unwrap_or("");

			url::Url::parse(&format!("{}://{}{}", Scheme, Authority, Path))
				.ok()
		},

		_ => None,
	}
}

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

		"showTextDocument" | "window.showTextDocument" => {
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
		// Repository. Trust is workspace-level: `isResourceTrusted` answers
		// from the workspace trust state and `requestResourceTrust` prompts
		// through the same workspace trust path.
		"Workspace.RequestResourceTrust" | "requestResourceTrust" => {
			effect!(run_time, {
				let Options = if Parameters.is_array() {
					M!(Parameters |> Key(0) |> Clone |> Null)
				} else {
					Parameters.clone()
				};

				let Trusted = run_time
					.Environment
					.RequestWorkSpaceTrust(Some(Options))
					.await
					.map_err(|Error| Error.to_string())?;

				Ok(json!({ "trusted": Trusted }))
			})
		},

		"Workspace.IsResourceTrusted" | "isResourceTrusted" => {
			effect!(run_time, {
				let Trusted = match UrlFromValue(&URIFromParams(&Parameters)) {
					Some(URI) => {
						run_time
							.Environment
							.IsResourceTrusted(URI)
							.await
							.map_err(|Error| Error.to_string())?
					},

					None => {
						run_time
							.Environment
							.IsWorkSpaceTrusted()
							.await
							.map_err(|Error| Error.to_string())?
					},
				};

				Ok(json!({ "trusted": Trusted }))
			})
		},

		// MainThreadWorkspaceShape.$requestWorkspaceTrust.
		"Workspace.RequestWorkspaceTrust" | "requestWorkspaceTrust" => {
			effect!(run_time, {
				let Options = if Parameters.is_array() {
					M!(Parameters |> Key(0) |> Clone |> Null)
				} else {
					Parameters.clone()
				};

				let Trusted = run_time
					.Environment
					.RequestWorkSpaceTrust(Some(Options))
					.await
					.map_err(|Error| Error.to_string())?;

				Ok(json!(Trusted))
			})
		},

		// MainThreadWorkspaceShape.$getWorkspaceFolderLocations: the main
		// thread asks for the current folder locations. The effect returns
		// the snapshot from ApplicationState.
		"Workspace.GetWorkspaceFolderLocations"
		| "getWorkspaceFolderLocations" => {
			effect!(run_time, {
				let Folders = run_time
					.Environment
					.ApplicationState
					.Workspace
					.GetWorkSpaceFolders();

				let Snapshot:Vec<Value> = Folders
					.iter()
					.map(|Folder| {
						json!({
							"index": Folder.Index,
							"name": Folder.Name,
							"uri": Folder.URI.to_string(),
						})
					})
					.collect();

				Ok(json!(Snapshot))
			})
		},

		"$updateWorkspaceFolders"
		| "updateWorkspaceFolders"
		| "Workspace.UpdateWorkspaceFolders" => {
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
		"Workspace.Save" | "save" => {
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

		// MainThreadWorkspaceShape.$checkExists(folders, includes, token):
		// probe the supplied folder/include paths through the filesystem
		// reader. True when any requested folder or include path exists.
		"checkExists" => {
			effect!(run_time, {
				let reader:Arc<dyn Reader::Trait> =
					run_time.Environment.Require();

				let Folders = Parameters
					.get(0)
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default();

				let Includes:Vec<String> = Parameters
					.get(1)
					.and_then(Value::as_array)
					.map(|Items| {
						Items
							.iter()
							.filter_map(Value::as_str)
							.map(str::to_string)
							.collect()
					})
					.unwrap_or_default();

				for Folder in Folders {
					let FolderText = match Folder {
						Value::String(Text) => Text,

						Value::Object(Object) => {
							Object
								.get("external")
								.or_else(|| Object.get("value"))
								.or_else(|| Object.get("path"))
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string()
						},

						_ => String::new(),
					};

					if FolderText.is_empty() {
						continue;
					}

					let Root = StripFileURI(&FolderText);

					let Candidates:Vec<std::path::PathBuf> =
						match Includes.is_empty() {
							true => vec![Root],

							false => {
								Includes
									.iter()
									.map(|Include| Root.join(Include))
									.collect()
							},
						};

					for Candidate in Candidates {
						if reader.StatFile(&Candidate).await.is_ok() {
							return Ok(json!(true));
						}
					}
				}

				Ok(json!(false))
			})
		},

		// MainThreadWorkspaceShape.$loadCertificates(): no certificate store.
		"loadCertificates" => {
			effect!(_run_time, { Ok(json!([])) })
		},

		// MainThreadWorkspaceShape.$lookupAuthorization /
		// $lookupKerberosAuthorization: no credential broker.
		"lookupAuthorization" | "lookupKerberosAuthorization" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		// MainThreadWorkspaceShape.$resolveProxy(url): no proxy resolver.
		"resolveProxy" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		// MainThreadWorkspaceShape encoding queries: report the caller's
		// requested encoding (or UTF-8) without probing the file bytes.
		"resolveDecoding" => {
			effect!(_run_time, {
				let Encoding = Parameters
					.get(1)
					.and_then(|Options| Options.get("encoding"))
					.and_then(Value::as_str)
					.unwrap_or("utf8")
					.to_string();

				Ok(json!({
					"candidateGuessEncodings": [],
					"guessEncoding": false,
					"preferredEncoding": Encoding,
				}))
			})
		},

		"resolveEncoding" => {
			effect!(_run_time, {
				let Encoding = Parameters
					.get(1)
					.and_then(|Options| Options.get("encoding"))
					.and_then(Value::as_str)
					.unwrap_or("utf8")
					.to_string();

				Ok(json!({ "addBOM": false, "encoding": Encoding }))
			})
		},

		"validateDetectedEncoding" => {
			effect!(_run_time, {
				let Requested = Parameters
					.get(2)
					.and_then(|Options| Options.get("encoding"))
					.and_then(Value::as_str)
					.map(str::to_string);

				let Detected = StringAt(&Parameters, 1);

				Ok(json!(Requested.unwrap_or_else(|| {
					match Detected.is_empty() {
						true => "utf8".to_string(),

						false => Detected,
					}
				})))
			})
		},

		// MainThreadWorkspaceShape canonical-URI and edit-session-identity
		// provider registrations: no registry in Mountain; acknowledge.
		"registerCanonicalUriProvider"
		| "unregisterCanonicalUriProvider"
		| "registerEditSessionIdentityProvider"
		| "unregisterEditSessionIdentityProvider" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		_ => None,
	}
}

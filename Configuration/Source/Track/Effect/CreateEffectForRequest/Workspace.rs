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
//! - A trust transition inside `RequestWorkSpaceTrust` also emits the Cocoon
//!   notifications `$onDidGrantWorkspaceTrust` and
//!   `$onDidChangeWorkspaceTrustedFolders`, so the effect arms make
//!   `workspace.onDidGrantWorkspaceTrust` /
//!   `workspace.onDidChangeWorkspaceTrustedFolders` reach extensions in
//!   addition to the `sky://workspace/trustChanged` renderer event.
//! - `Workspace.Save` fires `document.willSave` (1.5 s timeout) before
//!   `sky://workspace/save` and `$acceptModelSaved` afterwards. It also reads
//!   the `saveAs` flag from `$save(uri, { saveAs })` (second positional
//!   argument or object field): when true it sends `sky://workspace/saveAs`
//!   instead, so `vscode.workspace.saveAs(uri)` targets the requested URI
//!   under a new name. The Sky answer is normalized to a `URIComponents`
//!   object for Cocoon's `URI.revive` and used for `$acceptModelSaved`.
//! - `registerCanonicalUriProvider` / `registerEditSessionIdentityProvider`
//!   store the provider handle, scheme and owning sidecar in
//!   `MainThread.Services.CanonicalUriProviders` /
//!   `.EditSessionIdentityProviders` through the Workspace provider trait; the
//!   matching unregister arms remove the entry whose `handle` matches.
//!   `$updateWorkspaceFolders` also announces each added folder to the
//!   registered edit-session identity provider
//!   (`$onWillCreateEditSessionIdentity`, `$getEditSessionIdentifier`, and
//!   `$provideEditSessionIdentityMatch` against known identities).
//! - `getWorkspaceFolderLocations` (the wire name of
//!   `MainThreadWorkspaceShape.$getWorkspaceFolderLocations`, a void request)
//!   sends `ExtHostWorkspace$acceptWorkspaceFolderLocations` with one
//!   `{ folder, locations: [{ uri, name }] }` row per workspace folder and
//!   returns `null`; each folder's own URI is its only location because
//!   Mountain has no `FolderLocationService`. `Workspace.GetWorkspaceFolderLocations`
//!   keeps returning the flat `{ index, name, uri }` snapshot. Updating the
//!   workspace folders re-sends the same locations batch after
//!   `UpdateWorkSpaceFoldersAndNotify`.
//! - Refuses a method outside the list by returning `None` (mechanism: `match`
//!   in `Matches` and `CreateEffect`).
//!
//! ## Limits
//!
//! - Does not query OS resource trust or per-resource trust; the resource
//!   methods use the workspace trust answer.
//! - Does not fire `document.willSave` or `$acceptModelSaved` for a direct
//!   `Workspace.SaveAs` request (the `$save(..., { saveAs: true })` path
//!   through `Workspace.Save` does fire them).
//! - Does not return a full `TextEditor` from `showTextDocument`; Sky resolves
//!   with a `{ uri, viewColumn }` stub.
//! - Skips workspace folder additions with an unparseable URI or invalid DTO.
//! - Folder locations are derived from the folder URIs only: no resolver
//!   contributes additional or renamed locations, and a folder-location change
//!   is only pushed when `$getWorkspaceFolderLocations` is requested or the
//!   folder set changes, not when a resolver's answer would change.
//! - Provider registration/unregistration only updates Mountain state; the
//!   reverse canonical-URI and edit-session identity requests run from
//!   `WorkspaceProvider::IsResourceTrusted` and the folder-addition paths.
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

/// Builds the `IWorkspaceFolderLocationsDto[]` payload for every workspace
/// folder and sends it to the extension host; best-effort.
async fn SendWorkspaceFolderLocations(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,
) {
	let Folders = Environment
		.ApplicationState
		.Workspace
		.GetWorkSpaceFolders();

	let Data:Vec<Value> = Folders
		.iter()
		.map(|Folder| {
			let URI = Folder.URI.to_string();

			json!({
				"folder": URI,
				"locations": [{ "uri": URI, "name": Folder.Name }],
			})
		})
		.collect();

	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),

		"ExtHostWorkspace$acceptWorkspaceFolderLocations".to_string(),

		json!([Data]),
	)
	.await;
}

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

		// MainThreadWorkspaceShape.$getWorkspaceFolderLocations (wire name
		// `getWorkspaceFolderLocations`): the ext host asks the main thread to
		// resolve and keep current the locations of every workspace folder.
		// Answer with one `$acceptWorkspaceFolderLocations` batch whose rows
		// carry the folder URI as its only location, then return `null`.
		"getWorkspaceFolderLocations" => {
			effect!(run_time, {
				SendWorkspaceFolderLocations(&run_time.Environment).await;

				Ok(json!(null))
			})
		},

		// Snapshot of the current folder locations for callers that want the
		// flat `{ index, name, uri }` list instead of the ext-host push.
		"Workspace.GetWorkspaceFolderLocations" => {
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

				SendWorkspaceFolderLocations(&run_time.Environment).await;

				for (URIStr, _) in &Additions {
					if let Ok(FolderURI) = url::Url::parse(URIStr) {
						run_time
							.Environment
							.AnnounceWorkspaceFolderIdentity(&FolderURI)
							.await;
					}
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Workspace",
				))
			})
		},

		// `workspace.save(uri)` / `workspace.saveAs(uri)` - Cocoon's shim calls
		// this when an extension calls `vscode.workspace.save(uri)` or
		// `vscode.workspace.saveAs(uri)`. Upstream's
		// `MainThreadWorkspaceShape.$save(uri, { saveAs })` is the single entry
		// point for both, so the `saveAs` flag selects `sky://workspace/saveAs`;
		// ignoring it would save the requested URI in place instead of asking
		// for a new target. Route through Sky so the workbench's
		// `ITextFileService.save(uri)`/`saveAs(source)` can flush the dirty
		// working copy to disk. Returns the saved/target URI as URIComponents
		// so Cocoon's ext host `URI.revive(result)` accepts it.
		"Workspace.Save" | "save" => {
			effect!(run_time, {
				let URIVal = URIFromParams(&Parameters);

				let SaveAs = Parameters
					.get("saveAs")
					.and_then(Value::as_bool)
					.or_else(|| {
						Parameters
							.get(1)
							.and_then(|Options| Options.get("saveAs"))
							.and_then(Value::as_bool)
					})
					.unwrap_or(false);

				let SaveChannel = if SaveAs {
					"sky://workspace/saveAs"
				} else {
					"sky://workspace/save"
				};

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

					SaveChannel,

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

				// Sky resolves the saved resource as a string (or as URI
				// components). Cocoon's ext host revives the `$save` result
				// with `URI.revive`, which needs a URIComponents object, so
				// normalize a string answer before returning it.
				let NeedsNormalize = matches!(&SaveResult, Value::String(_))
					|| matches!(&SaveResult, Value::Object(Map) if Map.contains_key("scheme"));

				let SaveResult = if NeedsNormalize {
					crate::IPC::URIComponents::Normalize::Fn(Some(&SaveResult))
				} else {
					SaveResult
				};

				let SavedURI = if SaveResult.is_null() {
					URIVal.clone()
				} else {
					SaveResult.clone()
				};

				// Notify Cocoon that the file was saved so
				// `onDidSaveTextDocument`
				// fires for extension-triggered saves (format-on-save, etc.).
				// A saveAs reports the target URI returned by Sky.
				let _ = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),
					"$acceptModelSaved".to_string(),
					serde_json::json!({ "uri": SavedURI }),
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
					Ok(Result) => {
						let Resolved = if Result.is_null() {
							URIVal
						} else {
							Result
						};

						let NeedsNormalize = matches!(&Resolved, Value::String(_))
							|| matches!(&Resolved, Value::Object(Map) if Map.contains_key("scheme"));

						Ok(if NeedsNormalize {
							crate::IPC::URIComponents::Normalize::Fn(Some(
								&Resolved,
							))
						} else {
							Resolved
						})
					}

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
		// provider registrations. The register arms store the scheme -> handle
		// entry through the Workspace provider trait; the unregister arms
		// remove the entry whose handle matches from the same registry.
		"registerCanonicalUriProvider"
		| "unregisterCanonicalUriProvider"
		| "registerEditSessionIdentityProvider"
		| "unregisterEditSessionIdentityProvider" => {
			let Kind = MethodName.to_string();

			effect!(run_time, {
				let Handle = Parameters
					.get(0)
					.and_then(Value::as_u64)
					.or_else(|| {
						Parameters.get("handle").and_then(Value::as_u64)
					})
					.unwrap_or(0) as u32;

				let Scheme = Parameters
					.get(1)
					.and_then(Value::as_str)
					.or_else(|| {
						Parameters.get("scheme").and_then(Value::as_str)
					})
					.unwrap_or("")
					.to_string();

				let SideCar = "cocoon-main".to_string();

				match Kind.as_str() {
					"registerCanonicalUriProvider" => {
						run_time
							.Environment
							.RegisterCanonicalUriProvider(
								Scheme, Handle, SideCar,
							)
							.await
							.map_err(|Error| Error.to_string())?;
					},

					"unregisterCanonicalUriProvider" => {
						let _ = run_time
							.Environment
							.UnregisterCanonicalUriProvider(Handle);
					},

					"registerEditSessionIdentityProvider" => {
						run_time
							.Environment
							.RegisterEditSessionIdentityProvider(
								Scheme, Handle, SideCar,
							)
							.await
							.map_err(|Error| Error.to_string())?;
					},

					_ => {
						let _ = run_time
							.Environment
							.UnregisterEditSessionIdentityProvider(
								Handle,
							);
					},
				}

				Ok(json!(null))
			})
		},

		_ => None,
	}
}

//! # CreateEffectForRequest::FileSystem: the filesystem methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for `FileSystem.ReadFile`, `WriteFile`,
//!   `ReadDirectory`, `Stat`, `CreateDirectory`, `Delete`, `Rename`, `Copy`,
//!   the aliases `openDocument`, `readFile` and `stat`, and the MainThread
//!   `ensureActivation` and `onFileSystemChange` methods.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for the eight `FileSystem.*` methods.
//! - `MUST` reject an empty path in `ReadFile`, `WriteFile`, `ReadDirectory`
//!   and `Stat` before requiring the environment.
//! - `ReadFile` MUST return an empty schema list for
//!   `vscode://schemas-associations/`; `WriteFile` MUST accept only a
//!   base64-encoded string and MUST refuse a byte array.
//! - `FileSystem.ReadFile`, `WriteFile`, `ReadDirectory`, `Stat`,
//!   `CreateDirectory`, `Delete`, `Rename` and `Copy` pass the request path to
//!   the `Reader`/`Writer` trait impls unchanged; a path whose text carries a
//!   non-`file` URI scheme is forwarded there to the extension-host provider
//!   through `Environment::FileSystemProvider::Bridge` (mechanism:
//!   `StripFileURI` leaves non-`file` schemes verbatim).
//! - `ensureActivation` reports whether the scheme has a registered provider
//!   (mechanism: `Registry::Lookup`), asks the extension host to fire
//!   `onFileSystem:<scheme>` activation through `$activateByEvent` when the
//!   scheme is non-empty, and still acknowledges so activation requests do not
//!   stall; `onFileSystemChange` emits `sky://vfs/fileChange` with `{handle,
//!   changes}` and fans the same batch to correlated provider-scheme watchers
//!   as `$onFileEvent` through `FileWatcher::EmitProviderFileEvents` (the
//!   original ext-host session is restored from the provider watch table).
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - `readFile`/`stat` accept the Relay-normalised `{path, uri}` object and the
//!   positional path; `openDocument` emits `sky://editor/openDocument` and does
//!   not wait for the renderer.
//! - `WriteFile` writes empty bytes when the content argument is missing or
//!   neither a string nor an array.

/// Returns `true` when `MethodName` is a `FileSystem.*` method or one of the
/// folded aliases `openDocument`, `readFile` and `stat`.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("FileSystem").contains(&MethodName)
}

use std::sync::Arc;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use Common::{
	Environment::Requires::Trait as _,
	FileSystem::{Reader, Writer},
	IPC::Provider::Trait as _,
};
use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			BoolAt,
			StrAt,
			StrObjOrPos,
			StripFileURI,
		},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Returns Err with a "resource not found" message for an empty path.
/// Consistent with VS Code's FileSystemProvider contract for empty-path probes.
/// Validated before Environment.Require() in all four read/write handlers.
#[inline]
fn RequireNonEmptyPath(method:&str, path:&str) -> Result<(), String> {
	if path.is_empty() {
		Err(format!("{}: empty path (resource not found)", method))
	} else {
		Ok(())
	}
}

/// Converts a wire path (bare path, `file:` URI or provider-scheme URI) to the
/// path form the `Reader`/`Writer` trait impls take; non-`file` schemes stay
/// verbatim so the provider bridge can forward them.
#[inline]
fn LocalPathOf(Text:&str) -> std::path::PathBuf {
	std::path::PathBuf::from(StripFileURI(Text))
}

/// Builds the filesystem effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when a path is empty, base64 decoding fails, a
/// byte-array content is passed to `WriteFile`, or a reader/writer call
/// fails.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"FileSystem.ReadFile" | "readFile" => {
			effect!(run_time, {
				let path_str = StrObjOrPos(&Parameters, "path", 0);

				RequireNonEmptyPath("FileSystem.ReadFile", path_str)?;

				// vscode://schemas-associations/ is a synthetic URI emitted by
				// VS Code's JSON language server to request
				// schema associations from the host.
				// Mountain has no disk-backed file for this; return an empty
				// schema list so the language server does not
				// spin retrying.
				if path_str.starts_with("vscode://schemas-associations/") {
					let payload = serde_json::to_vec(&json!({ "schemas": [] }))
						.unwrap_or_else(|_| b"{\"schemas\":[]}".to_vec());

					return Ok(json!(payload));
				}

				let fs_reader:Arc<dyn Reader::Trait> =
					run_time.Environment.Require();

				let path = LocalPathOf(path_str);

				M!(fs_reader
					.ReadFile(&path)
					.await
					.map(|bytes| json!(bytes))
					|> Text)
			})
		},

		"FileSystem.WriteFile" => {
			effect!(run_time, {
				let path_str = StrAt(&Parameters, 0);

				RequireNonEmptyPath("FileSystem.WriteFile", path_str)?;

				let path = LocalPathOf(path_str);

				let content = Parameters.get(1).cloned();

				// Only base64-encoded strings are accepted.
				// The Value::Array path (per-byte u64 iteration) was removed:
				//   - O(N) enum-match per byte (200k matches for a 200 KB file)
				//   - filter_map silently drops bytes >127 from signed
				//     Int8Array serializers, causing silent data corruption
				let content_bytes = match content {
					Some(Value::String(s)) => {
						STANDARD.decode(&s).map_err(|e| {
							format!(
								"FileSystem.WriteFile: base64 decode failed: \
								 {}",
								e
							)
						})?
					},
					Some(Value::Array(_)) => {
						return Err("FileSystem.WriteFile: content must be \
						            base64-encoded string, not byte array"
							.to_string());
					},

					_ => vec![],
				};

				let fs_writer:Arc<dyn Writer::Trait> =
					run_time.Environment.Require();

				M!(fs_writer
					.WriteFile(&path, content_bytes, true, true)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"FileSystem.ReadDirectory" => {
			effect!(run_time, {
				let path_str = StrAt(&Parameters, 0);

				RequireNonEmptyPath("FileSystem.ReadDirectory", path_str)?;

				let fs_reader:Arc<dyn Reader::Trait> =
					run_time.Environment.Require();

				let path = LocalPathOf(path_str);

				M!(fs_reader
					.ReadDirectory(&path)
					.await
					.map(|entries| json!(entries))
					|> Text)
			})
		},

		"FileSystem.Stat" | "stat" => {
			effect!(run_time, {
				let path_str = StrObjOrPos(&Parameters, "path", 0);

				// Validate path before Environment.Require() - consistent with
				// ReadFile, WriteFile, ReadDirectory ordering.
				RequireNonEmptyPath("FileSystem.Stat", path_str)?;

				let fs_reader:Arc<dyn Reader::Trait> =
					run_time.Environment.Require();

				let path = LocalPathOf(path_str);

				M!(fs_reader
					.StatFile(&path)
					.await
					.map(|stat| json!(stat))
					|> Text)
			})
		},

		"FileSystem.CreateDirectory" => {
			effect!(run_time, {
				let fs_writer:Arc<dyn Writer::Trait> =
					run_time.Environment.Require();

				let path_str = StrAt(&Parameters, 0);

				let path = LocalPathOf(path_str);

				M!(fs_writer
					.CreateDirectory(&path, true)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"FileSystem.Delete" => {
			effect!(run_time, {
				let fs_writer:Arc<dyn Writer::Trait> =
					run_time.Environment.Require();

				let path_str = StrAt(&Parameters, 0);

				let path = LocalPathOf(path_str);

				let recursive = BoolAt(&Parameters, 1);

				M!(fs_writer
					.Delete(&path, recursive, false)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"FileSystem.Rename" => {
			effect!(run_time, {
				let fs_writer:Arc<dyn Writer::Trait> =
					run_time.Environment.Require();

				let source = StrAt(&Parameters, 0);

				let Target = StrAt(&Parameters, 1);

				M!(fs_writer
					.Rename(
						&LocalPathOf(source),

						&LocalPathOf(Target),

						true,
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"FileSystem.Copy" => {
			effect!(run_time, {
				let fs_writer:Arc<dyn Writer::Trait> =
					run_time.Environment.Require();

				let source = StrAt(&Parameters, 0);

				let Target = StrAt(&Parameters, 1);

				M!(fs_writer
					.Copy(
						&LocalPathOf(source),

						&LocalPathOf(Target),

						true,
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadFileSystemShape.$ensureActivation(scheme): report whether
		// the scheme has a registered provider. A scheme is normally
		// registered before the ext host awaits activation, but a missing
		// entry is acknowledged rather than failed so activation requests do
		// not stall while the registration notification is in flight.
		"ensureActivation" => {
			effect!(run_time, {
				let Scheme = StrObjOrPos(&Parameters, "scheme", 0);

				let Registered =
					crate::Environment::FileSystemProvider::Registry::Lookup(
						Scheme,
					)
					.is_some();

				if !Scheme.is_empty() {
					let ActivationEvent = format!("onFileSystem:{}", Scheme);

					let _ = run_time
						.Environment
						.SendRequestToSideCar(
							"cocoon-main".to_string(),
							"$activateByEvent".to_string(),
							json!({ "activationEvent": ActivationEvent }),
							15000,
						)
						.await;
				}

				dev_log!(
					"fs",
					"[ensureActivation] scheme '{}' registered={}; acknowledged",
					Scheme,
					Registered
				);

				Ok(json!(null))
			})
		},

		// MainThreadFileSystemShape.$onFileSystemChange(handle, resource):
		// fan the provider's change batch to the renderer's VFS watcher and to
		// the extension host's correlated provider-scheme watchers.
		"onFileSystemChange" => {
			effect!(run_time, {
				let Handle = Parameters.get(0).cloned().unwrap_or(Value::Null);

				let Changes = Parameters.get(1).cloned().unwrap_or(json!([]));

				let HandleNumber = match &Handle {
					Value::Number(Number) => Number.as_u64().unwrap_or(0),

					Value::String(Text) => Text.parse::<u64>().unwrap_or(0),

					_ => 0,
				};

				if HandleNumber > 0 {
					crate::Track::Effect::CreateEffectForRequest::FileWatcher::EmitProviderFileEvents(
						HandleNumber as u32,

						&Changes,
					)
					.await;
				}

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://vfs/fileChange",
					json!({ "changes": Changes, "handle": Handle }),
				);

				Ok(json!(null))
			})
		},

		// FileSystem alias for the document-open request. The explicit
		// Dispatcher route handles the MainThread call first; this arm keeps
		// the claim consistent for direct Track callers.
		"openDocument" => {
			effect!(run_time, {
				let URI = match &Parameters {
					Value::Object(Object) => {
						Object.get("uri").cloned().unwrap_or(Value::Null)
					},

					_ => Parameters.get(0).cloned().unwrap_or(Value::Null),
				};

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://editor/openDocument",
					json!({
						"preserveFocus": false,
						"uri": URI,
						"viewColumn": Value::Null,
					}),
				);

				Ok(json!(null))
			})
		},

		_ => None,
	}
}

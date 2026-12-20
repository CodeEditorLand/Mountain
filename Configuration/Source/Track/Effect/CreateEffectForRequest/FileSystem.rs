//! # CreateEffectForRequest::FileSystem: the filesystem methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for `FileSystem.ReadFile`, `WriteFile`,
//!   `ReadDirectory`, `Stat`, `CreateDirectory`, `Delete`, `Rename`, `Copy` and
//!   the aliases `openDocument`, `readFile` and `stat`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for the eight `FileSystem.*` methods.
//! - `MUST` reject an empty path in `ReadFile`, `WriteFile`, `ReadDirectory`
//!   and `Stat` before requiring the environment.
//! - `ReadFile` MUST return an empty schema list for
//!   `vscode://schemas-associations/`; `WriteFile` MUST accept only a
//!   base64-encoded string and MUST refuse a byte array.
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not build effects for the `openDocument`, `readFile` or `stat`
//!   aliases even though `Matches` accepts them; `CreateEffect` returns `None`
//!   for those names.
//! - `WriteFile` writes empty bytes when the content argument is missing or
//!   neither a string nor an array.

/// Returns `true` when `MethodName` is a `FileSystem.*` method or one of the
/// folded aliases `openDocument`, `readFile` and `stat`.
pub fn Matches(MethodName:&str) -> bool {

	match MethodName {
		"FileSystem.ReadFile"
		| "FileSystem.WriteFile"
		| "FileSystem.ReadDirectory"
		| "FileSystem.Stat"
		| "FileSystem.CreateDirectory"
		| "FileSystem.Delete"
		| "FileSystem.Rename"
		| "FileSystem.Copy"
		// Aliases folded from FileReadAlias to eliminate duplicate cold-path checks.
		| "openDocument"
		| "readFile"
		| "stat" => true,

		_ => false,
	}
}

use std::sync::Arc;

use base64::{Engine as _, engine::general_purpose::STANDARD};

use Common::{
	Environment::Requires::Trait as _,
	FileSystem::{Reader, Writer},
};

use serde_json::{Value, json};

use tauri::Runtime;

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::{BoolAt, StrAt, StripFileURI},
	MappedEffectType::MappedEffect,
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
		"FileSystem.ReadFile" => {
			effect!(run_time, {
				let path_str = StrAt(&Parameters, 0);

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

				let path = std::path::PathBuf::from(StripFileURI(path_str));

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

				let path = std::path::PathBuf::from(StripFileURI(path_str));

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

				let path = std::path::PathBuf::from(StripFileURI(path_str));

				M!(fs_reader
					.ReadDirectory(&path)
					.await
					.map(|entries| json!(entries))
					|> Text)
			})
		},

		"FileSystem.Stat" => {
			effect!(run_time, {
				let path_str = StrAt(&Parameters, 0);

				// Validate path before Environment.Require() - consistent with
				// ReadFile, WriteFile, ReadDirectory ordering.
				RequireNonEmptyPath("FileSystem.Stat", path_str)?;

				let fs_reader:Arc<dyn Reader::Trait> =
					run_time.Environment.Require();

				let path = std::path::PathBuf::from(StripFileURI(path_str));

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

				let path = std::path::PathBuf::from(StripFileURI(path_str));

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

				let path = std::path::PathBuf::from(StripFileURI(path_str));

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
						&std::path::PathBuf::from(StripFileURI(source)),

						&std::path::PathBuf::from(StripFileURI(Target)),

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
						&std::path::PathBuf::from(StripFileURI(source)),

						&std::path::PathBuf::from(StripFileURI(Target)),

						true,
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		_ => None,
	}
}

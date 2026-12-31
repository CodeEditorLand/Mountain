//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Search::FindFiles: find workspace files
//!
//! ## Contract
//!
//! - `Fn(Arc<ApplicationRunTime>, Vec<Value>) -> Result<Value, String>`:
//!   delegates to the `Search` Track effect `findFiles`
//!   (`CreateEffectForRequest::Search::CreateEffect::Fn("findFiles", [include,
//!   options])`), which runs `Workspace::Provider::Trait::FindFilesInWorkSpace`
//!   with include/exclude patterns, max results, ignore-files (default `true`)
//!   and follow-symlinks flags, returning URI strings as a JSON array. One
//!   implementation serves both the Wind `search:findFiles` route and the
//!   ext-host `findFiles` effect.
//! - `MUST` default ignore-files to `true` and follow-symlinks to `false`.
//! - Refuses when slot 0 is missing: `Err("search:findFiles requires include
//!   pattern in slot 0")` (mechanism: `Option::ok_or_else` on `Result`); effect
//!   build/run errors are stringified.
//!
//! ## Limits
//!
//! - Does not validate the include/exclude pattern types; values are forwarded
//!   as JSON.
//! - Does not check that the provider returns sorted or deduplicated URIs.

/// Finds workspace files for the include/exclude patterns in the argument
/// slots and returns matching URIs as a JSON array of strings.
///
/// # Errors
///
/// Returns `Err` when slot 0 (the include pattern) is missing or when the
/// `findFiles` effect cannot be built or fails.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let IncludePattern = Arguments.first().cloned().ok_or_else(|| {
		"search:findFiles requires include pattern in slot 0".to_string()
	})?;

	let UseIgnoreFiles = ArgBoolTrue(&Arguments, 3);

	let FollowSymlinks = ArgBool(&Arguments, 4);

	// The Track `findFiles` effect owns the `FindFilesInWorkSpace` call and
	// its option defaults; this handler only translates the positional wire
	// shape into the effect's `[pattern, options]` parameters.
	let Options = json!({
		"exclude": Arguments.get(1).cloned().filter(|V| !V.is_null()),
		"followSymlinks": FollowSymlinks,
		"maxResults": Arguments.get(2).and_then(Value::as_u64),
		"useIgnoreFiles": UseIgnoreFiles,
	});

	let Parameters = json!([IncludePattern, Options]);

	match Search::CreateEffect::Fn::<tauri::Wry>("findFiles", Parameters) {
		Some(Ok(Effect)) => Effect(RunTime).await,

		Some(Err(Error)) => Err(Error),

		None => {
			Err("search:findFiles requires include pattern in slot 0"
				.to_string())
		},
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{
		ArgBool::Fn as ArgBool,
		ArgBoolTrue::Fn as ArgBoolTrue,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Search,
};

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
//! - Validates the positional shapes only: `IncludePattern` is a glob string or
//!   a `{ base, pattern }` RelativePattern object with a non-empty `pattern`;
//!   `ExcludePattern` is a glob string, a `string[]`, or a `{ base, pattern }`
//!   RelativePattern object. Other shapes are refused with a typed message
//!   instead of being forwarded as JSON.
//! - The provider (`FindFilesInWorkSpace`) returns URIs in ascending `resource`
//!   order deduplicated by URI string (stable `sort_by` then `dedup_by`), which
//!   is the contract callers may rely on.

/// Finds workspace files for the include/exclude patterns in the argument
/// slots and returns matching URIs as a JSON array of strings.
///
/// # Errors
///
/// Returns `Err` when slot 0 (the include pattern) is missing or when the
/// `findFiles` effect cannot be built or fails.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let IncludePattern = Arguments.first().cloned().ok_or_else(|| {
		"search:findFiles requires include pattern in slot 0".to_string()
	})?;

	// Host-side root/pattern normalization: refuse a missing, empty or
	// mistyped include root instead of running a walk that silently matches
	// nothing, and validate the exclude shape the same way.
	let IncludeValid = match &IncludePattern {
		Value::String(Pattern) => !Pattern.trim().is_empty(),

		Value::Object(Object) => {
			Object
				.get("pattern")
				.and_then(Value::as_str)
				.map(|Pattern| !Pattern.trim().is_empty())
				.unwrap_or(false)
		},

		_ => false,
	};

	if !IncludeValid {
		return Err(
			"search:findFiles include pattern in slot 0 must be a non-empty glob \
			 string or a { base, pattern } RelativePattern"
				.to_string(),
		);
	}

	let ExcludeValid = match Arguments.get(1) {
		None | Some(Value::Null) => true,

		Some(Value::String(Pattern)) => !Pattern.trim().is_empty(),

		Some(Value::Array(Items)) => {
			Items.iter().all(|Item| {
				match Item {
					Value::String(Pattern) => !Pattern.trim().is_empty(),
					Value::Object(Object) => {
						Object
							.get("pattern")
							.and_then(Value::as_str)
							.map(|Pattern| !Pattern.trim().is_empty())
							.unwrap_or(false)
					},
					_ => false,
				}
			})
		},

		Some(Value::Object(Object)) => {
			Object
				.get("pattern")
				.and_then(Value::as_str)
				.map(|Pattern| !Pattern.trim().is_empty())
				.unwrap_or(false)
		},

		_ => false,
	};

	if !ExcludeValid {
		return Err(
			"search:findFiles exclude pattern in slot 1 must be null, a non-empty \
			 glob string, a string[] of globs or a { base, pattern } \
			 RelativePattern"
				.to_string(),
		);
	}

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

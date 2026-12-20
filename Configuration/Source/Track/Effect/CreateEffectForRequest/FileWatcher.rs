//! # CreateEffectForRequest::FileWatcher: the file-watcher methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for `FileWatcher.Watch`, `Unwatch`,
//!   `WatchStatus`, `Register` and `Unregister`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for `FileWatcher.Register` and
//!   `FileWatcher.Unregister`.
//! - `Register` MUST accept a string or number handle, a recursive flag
//!   defaulting true and a non-empty pattern filter; `Unregister` MUST accept
//!   the same handle shapes.
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not build effects for `Watch`, `Unwatch` or `WatchStatus` even though
//!   `Matches` accepts them; `CreateEffect` returns `None` for those names.

/// Returns `true` when `MethodName` is one of the five file-watcher methods.
pub fn Matches(MethodName:&str) -> bool {

	match MethodName {
		"FileWatcher.Watch"
		| "FileWatcher.Unwatch"
		| "FileWatcher.WatchStatus"
		| "FileWatcher.Register"
		| "FileWatcher.Unregister" => true,

		_ => false,
	}
}

use std::sync::Arc;

use Common::{Environment::Requires::Trait as _, FileSystem::Watcher};

use serde_json::{Value, json};

use tauri::Runtime;

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::{BoolAtTrue, StringAt},
	MappedEffectType::MappedEffect,
};

/// Builds the file-watcher effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when `RegisterWatcher` or `UnregisterWatcher` fails.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"FileWatcher.Register" => {
			effect!(run_time, {
				let provider:Arc<dyn Watcher::Trait> =
					run_time.Environment.Require();

				// Cocoon's `NextProviderHandle()` returns a number;
				// older callers pass a string. Accept both shapes
				// rather than silently collapsing numbers to "".
				let Handle = match Parameters.get(0) {
					Some(Value::String(S)) => S.clone(),
					Some(Value::Number(N)) => N.to_string(),
					_ => String::new(),
				};

				let Root = StringAt(&Parameters, 1);

				let IsRecursive = BoolAtTrue(&Parameters, 2);

				let Pattern = Parameters
					.get(3)
					.and_then(Value::as_str)
					.map(str::to_string)
					.filter(|Pat| !Pat.is_empty());

				M!(provider
					.RegisterWatcher(
						Handle,

						std::path::PathBuf::from(Root),

						IsRecursive,

						Pattern,
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"FileWatcher.Unregister" => {
			effect!(run_time, {
				let provider:Arc<dyn Watcher::Trait> =
					run_time.Environment.Require();

				let Handle = match Parameters.get(0) {
					Some(Value::String(S)) => S.clone(),
					Some(Value::Number(N)) => N.to_string(),
					_ => String::new(),
				};

				M!(provider
					.UnregisterWatcher(Handle)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		_ => None,
	}
}

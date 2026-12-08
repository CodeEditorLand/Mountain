//! # CreateEffectForRequest::Search: the search method
//!
//! ## What this is
//!
//! Answers for `Search.TextSearch`, building the effect that carries out each
//! one. `Matches` decides whether a method belongs here; `CreateEffect` returns
//! `None` when it does not and the built effect when it does.
//!
//! ## What it refuses
//!
//! - A method outside that list: `Matches` compares against literal names, so
//!   no neighbouring RPC method is silently absorbed by this module.

/// matches.
pub fn Matches(MethodName:&str) -> bool {
	match MethodName {
		"findFiles" | "findTextInFiles" | "Search.TextSearch" => true,

		_ => false,
	}
}

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::Runtime;
use CommonLibrary::{
	Environment::Requires::Trait as _,
	Search,
	Search::Provider::Trait as _,
	Workspace,
	Workspace::Provider::Trait as _,
};

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::val_at,
	MappedEffectType::MappedEffect,
};

/// Creates effect.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"findFiles" | "findTextInFiles" => {
			let MethodNameOwned = MethodName.to_string();

			crate::effect!(run_time, {
				let _workspace:Arc<dyn Workspace::Provider::Trait> =
					run_time.Environment.Require();

				let provider:Arc<dyn Search::Provider::Trait> =
					run_time.Environment.Require();

				// Accept three call shapes:
				//   - `{pattern, options}` named form
				//   - `[pattern, options]` positional from
				//     `TryMountainThenNode` Cocoon path
				//   - `pattern` bare (legacy single-arg)
				let Args = match Parameters.as_object() {
					Some(Object) => {
						(
							Object.get("pattern").cloned().unwrap_or_default(),
							Object.get("options").cloned().unwrap_or_default(),
						)
					},

					_ => {
						if Parameters.is_array() {
							(val_at(&Parameters, 0), val_at(&Parameters, 1))
						} else {
							(Parameters.clone(), Value::Null)
						}
					},
				};

				let (Pattern, Options) = Args;

				if MethodNameOwned == "findTextInFiles" {
					return provider
						.TextSearch(Pattern, Options)
						.await
						.map_err(|e| e.to_string());
				}

				// `findFiles` - delegate to
				// `WorkspaceProvider::FindFilesInWorkspace` so we
				// get the same `ignore`-aware glob walker that
				// `search:fileSearch` uses. The trait returns
				// `Vec<Url>`; map to `Vec<String>` for the wire.
				if Pattern.is_null() {
					return Ok(json!([]));
				}

				let Exclude =
					Options.get("exclude").cloned().filter(|V| !V.is_null());

				let MaxResults = Options
					.get("maxResults")
					.and_then(Value::as_u64)
					.map(|N| N as usize);

				let UseIgnoreFiles = Options
					.get("useIgnoreFiles")
					.and_then(Value::as_bool)
					.unwrap_or(true);

				let FollowSymlinks = Options
					.get("followSymlinks")
					.and_then(Value::as_bool)
					.unwrap_or(false);

				let URLs = run_time
					.Environment
					.FindFilesInWorkspace(
						Pattern,
						Exclude,
						MaxResults,
						UseIgnoreFiles,
						FollowSymlinks,
					)
					.await
					.map_err(|Error| Error.to_string())?;

				Ok(json!(
					URLs.into_iter().map(|U| U.to_string()).collect::<Vec<_>>()
				))
			})
		},

		"Search.TextSearch" => {
			crate::effect!(run_time, {
				let provider:Arc<dyn Search::Provider::Trait> =
					run_time.Environment.Require();

				let query = val_at(&Parameters, 0);

				let options = val_at(&Parameters, 1);

				provider
					.TextSearch(query, options)
					.await
					.map_err(|e| e.to_string())
			})
		},

		_ => None,
	}
}

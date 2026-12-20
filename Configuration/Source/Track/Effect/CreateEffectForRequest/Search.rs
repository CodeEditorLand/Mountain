//! # CreateEffectForRequest::Search: the search methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true only for `findFiles`, `findTextInFiles` and
//!   `Search.TextSearch`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods.
//! - `findTextInFiles` and `Search.TextSearch` MUST call the search provider's
//!   `TextSearch`; `findFiles` MUST call
//!   `WorkspaceProvider::FindFilesInWorkSpace` and return an empty array for a
//!   null pattern.
//! - `findFiles` MUST default `useIgnoreFiles` to `true` and `followSymlinks`
//!   to `false`.
//! - Refuses any other method with `Matches == false` and `CreateEffect ==
//!   None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not implement a search engine; it delegates to the providers.
//! - `findFiles` accepts only the object, array or bare-pattern call shapes.

/// Returns `true` when `MethodName` is `findFiles`, `findTextInFiles` or
/// `Search.TextSearch`.
pub fn Matches(MethodName:&str) -> bool {

	match MethodName {
		"findFiles" | "findTextInFiles" | "Search.TextSearch" => true,

		_ => false,
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::Runtime;

use Common::{
	Environment::Requires::Trait as _,
	Search,
	Search::Trait as _,
	Workspace,
	Workspace::Provider::Trait as _,
};

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::ValAt,
	MappedEffectType::MappedEffect,
};

/// Builds the search effect for `MethodName`, or returns `None` for a method
/// this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when `TextSearch` or `FindFilesInWorkSpace` fails.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"findFiles" | "findTextInFiles" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				let _workspace:Arc<dyn Workspace::Provider::Trait> =
					run_time.Environment.Require();

				let provider:Arc<dyn Search::Trait> =
					run_time.Environment.Require();

				// Accept three call shapes:
				//   - `{pattern, options}` named form
				//   - `[pattern, options]` positional from
				//     `TryMountainThenNode` Cocoon path
				//   - `pattern` bare (legacy single-arg)
				let Args = match Parameters.as_object() {
					Some(Object) => {
						(
							M!(Object |> Key("pattern") |> Clone |> Null),

							M!(Object |> Key("options") |> Clone |> Null),
						)
					},

					_ => {
						if Parameters.is_array() {
							(ValAt(&Parameters, 0), ValAt(&Parameters, 1))
						} else {
							(Parameters.clone(), Value::Null)
						}
					},
				};

				let (Pattern, Options) = Args;

				if MethodNameOwned == "findTextInFiles" {
					return M!(provider
						.TextSearch(Pattern, Options)
						.await
						|> Text);
				}

				// `findFiles` - delegate to
				// `WorkspaceProvider::FindFilesInWorkSpace` so we
				// get the same `ignore`-aware glob walker that
				// `search:fileSearch` uses. The trait returns
				// `Vec<URL>`; map to `Vec<String>` for the wire.
				if Pattern.is_null() {
					return Ok(json!([]));
				}

				let Exclude = M!(Options
					|> Key("exclude")
					|> Clone
					|> Filtered(|V| !V.is_null()));

				let MaxResults = M!(Options
					|> Key("maxResults")
					|> Numbered
					|> Map(|N| N as usize));

				let UseIgnoreFiles =
					M!(Options |> Key("useIgnoreFiles") |> Flagged |> Or(true));

				let FollowSymlinks = M!(Options |> Key("followSymlinks") |> Flagged |> Or(false));

				let URLs = run_time
					.Environment
					.FindFilesInWorkSpace(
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
			effect!(run_time, {
				let provider:Arc<dyn Search::Trait> =
					run_time.Environment.Require();

				let query = ValAt(&Parameters, 0);

				let options = ValAt(&Parameters, 1);

				M!(provider
					.TextSearch(query, options)
					.await
					|> Text)
			})
		},

		_ => None,
	}
}

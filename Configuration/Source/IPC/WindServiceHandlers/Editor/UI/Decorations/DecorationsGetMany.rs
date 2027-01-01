//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Decorations::DecorationsGetMany: bulk read decorations
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: reads decorations
//!   for the URI strings in the `Arguments[0]` array from the in-memory cache
//!   and returns an object mapping present URIs to decorations.
//! - `MUST` omit URIs with no cached decoration.
//! - Refuses a missing or non-array argument by returning an empty object
//!   (mechanism: `Default` on the parsed list).
//!
//! ## Limits
//!
//! - Does not query providers; only cached decorations are returned.
//! - Ignores non-string elements in the URI array.
//! - Never returns `Err`.

/// Reads cached decorations for the URI array in the first argument.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let URIs: Vec<String> = M!(Arguments
		.first()
		.and_then(|V| V.as_array())
		.map(|Arr| {
			Arr.iter().filter_map(|U| U.as_str().map(str::to_owned)).collect()
		})
		|> Default);

	let mut Result = serde_json::Map::new();

	for URI in &URIs {
		match RunTime
			.Environment
			.ApplicationState
			.Feature
			.Decorations
			.GetDecoration(URI)
		{
			Some(Decoration) => {
				Result.insert(URI.clone(), Decoration);
			},

			None => {},
		}
	}

	Ok(Value::Object(Result))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

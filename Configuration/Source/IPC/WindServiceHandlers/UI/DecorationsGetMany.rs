//! # Mountain::IPC::WindServiceHandlers::UI::DecorationsGetMany
//!
//! ## What this is
//!
//! Wire method `decorations:getMany`: bulk-reads decorations for the array of
//! URIs in argument 0 from the in-memory cache, returning a map of URI →
//! decoration for the ones present.
//!
//! ## What it refuses
//!
//! - A missing or non-array argument: yields an empty map; unknown URIs are
//!   omitted.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Uris:Vec<String> = M!(Arguments
		.first()
		.and_then(|V| V.as_array())
		.map(|Arr| {
			Arr.iter().filter_map(|U| U.as_str().map(str::to_owned)).collect()
		})
		|> Default);

	let mut Result = serde_json::Map::new();

	for URI in &Uris {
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

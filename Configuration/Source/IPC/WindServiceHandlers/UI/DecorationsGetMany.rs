//! Wire method: `decorations:getMany`.
//! Bulk-reads decorations for an array of URIs from the in-memory cache.

use std::sync::Arc;

use FactoryMacro::T;
use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Uris:Vec<String> = T!(Arguments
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

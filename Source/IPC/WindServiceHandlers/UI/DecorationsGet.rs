//! Wire method: `decorations:get`.
//! Reads a URI decoration from cache, then falls back to a registered
//! FileDecoration provider via Cocoon gRPC.

use std::sync::Arc;

use serde_json::Value;
use CommonLibrary::LanguageFeature::Registry::Trait as _;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let URI = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("decorations:get requires uri".to_string())?;

	if let Some(Cached) = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Decorations
		.GetDecoration(URI)
	{
		return Ok(Cached);
	}

	if let Ok(ParsedURI) = url::Url::parse(URI) {
		match RunTime.Environment.ProvideFileDecoration(ParsedURI).await {
			Ok(Some(Result)) => {
				RunTime
					.Environment
					.ApplicationState
					.Feature
					.Decorations
					.SetDecoration(URI, Result.clone());

				return Ok(Result);
			},

			Ok(None) => {},

			Err(E) => {
				crate::dev_log!(
					"decorations",
					"warn: [DecorationsGet] provider error for {}: {}",
					URI,
					E
				);
			},
		}
	}

	Ok(Value::Null)
}

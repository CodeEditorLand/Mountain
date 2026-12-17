//! # Mountain::IPC::WindServiceHandlers::UI::DecorationsGet
//!
//! ## What this is
//!
//! Wire method `decorations:get`: reads a URI decoration from cache, then falls
//! back to a registered `FileDecoration` provider via Cocoon gRPC and caches
//! the result.
//!
//! ## What it refuses
//!
//! - Missing/non-string URI: `"decorations:get requires uri"`; provider and
//!   parse errors are logged and yield `null`.

use std::sync::Arc;

use serde_json::Value;
use CommonLibrary::LanguageFeature::Registry::Trait as _;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let URI = M!(
		Arguments
			|> First
			|> Texted
			|> Require("decorations:get requires uri")
	)?;

	match RunTime
		.Environment
		.ApplicationState
		.Feature
		.Decorations
		.GetDecoration(URI)
	{
		Some(Cached) => {
			return Ok(Cached);
		},

		None => {},
	}

	match url::Url::parse(URI) {
		Ok(ParsedURI) => {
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
					dev_log!(
						"decorations",
						"warn: [DecorationsGet] provider error for {}: {}",
						URI,
						E
					);
				},
			}
		},

		Err(_) => {},
	}

	Ok(Value::Null)
}

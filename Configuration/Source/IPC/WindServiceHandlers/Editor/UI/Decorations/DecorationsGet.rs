//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Decorations::DecorationsGet: read one decoration
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: returns the cached
//!   decoration for the URI string in `Arguments[0]`, or asks the registered
//!   `FileDecoration` provider through Cocoon, caches a found result, and
//!   returns it.
//! - Refuses a missing or non-string URI when `Arguments[0]` is absent or not a
//!   string (mechanism: `Result` via `Require("decorations:get requires
//!   uri")`).
//! - Refuses an unparsable URI by returning `null` without querying the
//!   provider (mechanism: `match` on `URL::parse`).
//! - Refuses provider errors by logging a warning and returning `null`
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not cache `None` results.
//! - Does not log URI parse failures.

/// Returns the decoration for the URI in the first argument, caching provider
/// results.
///
/// # Errors
///
/// Returns `Err` when the first argument is missing or not a string.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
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
					#[cfg(not(feature = "ReactorDecorations"))]
					RunTime
						.Environment
						.ApplicationState
						.Feature
						.Decorations
						.SetDecoration(URI, Result.clone());

					#[cfg(feature = "ReactorDecorations")]
					RunTime
						.Environment
						.ApplicationState
						.Feature
						.Decorations
						.SetDecoration(URI, Result.clone())
						.await;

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

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"UI:DecorationsGet",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;
use Common::LanguageFeature::Registry::ContractRegistryTrait as _;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

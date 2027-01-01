//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Decorations::DecorationsSet: store one decoration
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: stores the value in
//!   `Arguments[1]` as the decoration for the URI string in `Arguments[0]` and
//!   returns `null`.
//! - Refuses a missing or non-string URI when `Arguments[0]` is absent or not a
//!   string (mechanism: `Result` via `ok_or`).
//!
//! ## Limits
//!
//! - Does not validate the decoration value; a missing `Arguments[1]` stores
//!   JSON `null`.
//! - Does not notify the renderer or a provider.

/// Stores the decoration for the URI in the first argument.
///
/// # Errors
///
/// Returns `Err` when the first argument is missing or not a string.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let URI = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("decorations:set requires uri".to_string())?;

	let Decoration = ArgVal(&Arguments, 1);

	#[cfg(not(feature = "ReactorDecorations"))]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Decorations
		.SetDecoration(URI, Decoration);

	#[cfg(feature = "ReactorDecorations")]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Decorations
		.SetDecoration(URI, Decoration)
		.await;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"UI:DecorationsSet",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgVal::Fn as ArgVal,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};

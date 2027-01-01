//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Decorations::DecorationsClear: clear decorations
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: clears the
//!   decoration for the URI string in `Arguments[0]` and returns `null`.
//! - Refuses a missing or non-string URI when `Arguments[0]` is absent or not a
//!   string (mechanism: `Result` via `ok_or`).
//!
//! ## Limits
//!
//! - Does not report whether a decoration existed.
//! - Does not notify a provider; it only updates the in-memory map.

/// Clears the decoration for the URI in the first argument.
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
		.ok_or("decorations:clear requires uri".to_string())?;

	#[cfg(not(feature = "ReactorDecorations"))]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Decorations
		.ClearDecoration(URI);

	#[cfg(feature = "ReactorDecorations")]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Decorations
		.ClearDecoration(URI)
		.await;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"UI:DecorationsClear",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

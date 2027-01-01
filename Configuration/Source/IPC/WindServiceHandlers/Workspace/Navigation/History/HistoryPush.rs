//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Navigation::History::HistoryPush: push a history URI
//!
//! ## Contract
//!
//! - `Fn(Arc<ApplicationRunTime>, Vec<Value>) -> Result<Value, String>`: reads
//!   slot 0 as a string, truncates the forward tail at `Index + 1`, appends the
//!   URI as the active entry and returns `null`.
//! - Refuses `Fn` ... `Arguments` ... when slot 0 is missing or not a string:
//!   `Err("history:push requires uri")` (mechanism: `Option::ok_or` on
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not deduplicate entries or cap the stack length.

/// Pushes the URI in slot 0 onto the navigation history and returns JSON
/// `null`.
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
		.ok_or("history:push requires uri".to_string())?
		.to_owned();

	// Under `ReactorNavigation` the state writer is async (it awaits the
	// navigation-history actor's reply); default mode keeps the original
	// synchronous call.
	#[cfg(not(feature = "ReactorNavigation"))]
	RunTime.Environment.ApplicationState.Feature.NavigationHistory.Push(URI);

	#[cfg(feature = "ReactorNavigation")]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.NavigationHistory
		.Push(URI)
		.await;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Navigation:HistoryPush",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

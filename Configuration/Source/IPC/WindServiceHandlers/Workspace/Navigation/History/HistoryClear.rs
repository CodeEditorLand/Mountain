//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Navigation::History::HistoryClear: clear navigation history
//!
//! ## Contract
//!
//! - `Fn(Arc<ApplicationRunTime>) -> Result<Value, String>`: clears the
//!   navigation-history stack, resets the cursor to 0 and returns `null`.
//! - `MUST NOT` return the cleared entries.
//!
//! ## Limits
//!
//! - Never returns `Err`; does not restore or report previous entries.

/// Clears the navigation-history stack and returns JSON `null`.
///
/// Always returns `Ok`; the cursor is reset to 0.
pub async fn Fn(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
	// Under `ReactorNavigation` the state writer is async (it awaits the
	// navigation-history actor's reply); default mode keeps the original
	// synchronous call.
	#[cfg(not(feature = "ReactorNavigation"))]
	RunTime.Environment.ApplicationState.Feature.NavigationHistory.Clear();

	#[cfg(feature = "ReactorNavigation")]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.NavigationHistory
		.Clear()
		.await;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Navigation:HistoryClear",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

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
pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	RunTime.Environment.ApplicationState.Feature.NavigationHistory.Clear();

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New(
			"Navigation:HistoryClear",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;

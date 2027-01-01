//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Lifecycle::LifecycleGetPhase: report the current lifecycle phase
//!
//! ## Contract
//!
//! - `Fn(<RunTime>) -> Result<Value, String>`: handles wire method
//!   `lifecycle:getPhase`; returns the lifecycle feature state's current phase
//!   as a JSON number (1 Starting, 2 Ready, 3 Restored, 4 Eventually).
//! - `MUST` return `Ok`; the handler has no error path (mechanism: constant
//!   `Ok` body).
//!
//! ## Limits
//!
//! - Reads in-memory state only; the phase starts at 1 on every process start.

/// Returns the current lifecycle phase number.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {

	Ok(json!(RunTime.Environment.ApplicationState.Feature.Lifecycle.GetPhase()))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

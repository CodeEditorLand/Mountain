//! # LibraryMountain::Environment::Runtime::TestProvider::TestRun: active test run record
//!
//! ## Contract
//!
//! - `Struct` records one test run: `RunIdentifier`, `ControllerIdentifier`,
//!   `Status`, `StartedAt` and `Results` keyed by test identifier; it is stored
//!   in `TestProviderState::Struct::ActiveRuns`.
//!
//! ## Limits
//!
//! - Nothing at this level: plain in-memory data; it holds no lock and records
//!   no completion time.

/// Record of an active (or recently completed) test run.
///
/// Tracks the run identifier, owning controller, current status, start
/// time, and per-test results. Stored in
/// `TestProviderState::Struct::ActiveRuns` for the run duration.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Unique identifier for this test run.
	pub RunIdentifier:String,

	/// Identifier of the controller that owns this run.
	pub ControllerIdentifier:String,

	/// Current lifecycle status (Queued, Running, ...).
	pub Status:TestRunStatus::Enum,

	/// Instant when this run started.
	pub StartedAt:std::time::Instant,

	/// Per-test outcomes keyed by test identifier.
	pub Results:HashMap<String, TestResult::Struct>,
}

use std::collections::HashMap;

use crate::Environment::TestProvider::{TestResult, TestRunStatus};

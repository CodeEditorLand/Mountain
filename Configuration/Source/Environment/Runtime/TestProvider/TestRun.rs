//! # LibraryMountain::Environment::Runtime::TestProvider::TestRun: active test run record
//!
//! ## Contract
//!
//! - `TestProviderTestRun` records one test run: `RunIdentifier`,
//!   `ControllerIdentifier`, `Status`, `StartedAt` and `Results` keyed by test
//!   identifier; it is stored in
//!   `TestProviderState::StateTestProviderState::ActiveRuns`.
//!
//! ## Limits
//!
//! - Nothing at this level: plain in-memory data; it holds no lock and records
//!   no completion time.

/// Record of an active (or recently completed) test run.
///
/// Tracks the run identifier, owning controller, current status, start
/// time, and per-test results. Stored in
/// `TestProviderState::StateTestProviderState::ActiveRuns` for the run
/// duration.
#[derive(Debug, Clone)]
pub struct TestProviderTestRun {
	/// Unique identifier for this test run.
	pub RunIdentifier: String,

	/// Identifier of the controller that owns this run.
	pub ControllerIdentifier: String,

	/// Current lifecycle status (Queued, Running, ...).
	pub Status: TestRunStatus::TestProviderTestRunStatusEnumType,

	/// Wall-clock epoch milliseconds when this run started.
	pub StartedAt: u64,

	/// Per-test outcomes keyed by test identifier.
	pub Results: bbtree::unsync::BBTreeMap<
		String,
		TestResult::TestProviderTestResultRowType,
	>,
}

use crate::Environment::TestProvider::{TestResult, TestRunStatus};

//! # LibraryMountain::Environment::Runtime::TestProvider::TestResult: per-test outcome record
//!
//! ## Contract
//!
//! - `TestProviderTestResultRowType` records one test outcome:
//!   `TestIdentifier`, `FullName`, `Status`, optional `DurationMs`,
//!   `ErrorMessage` and `StackTrace`.
//!
//! ## Limits
//!
//! - Nothing at this level: plain serializable data; it validates no field and
//!   does not require error details for failed results.

/// Outcome of a single test execution.
///
/// Carries the test identifier, fully-qualified name, run status,
/// optional duration, and optional error details populated on failure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestProviderTestResultRowType {
	/// Unique identifier for this test within its controller.
	pub TestIdentifier: String,

	/// Fully-qualified human-readable test name.
	pub FullName: String,

	/// Execution status (Passed, Failed, Skipped, Errored).
	pub Status: TestRunStatus::TestProviderTestRunStatusEnumType,

	/// Execution duration in milliseconds, if measured.
	pub DurationMs: Option<u64>,

	/// Error message string, populated on failure.
	pub ErrorMessage: Option<String>,

	/// Stack trace string, populated on failure.
	pub StackTrace: Option<String>,
}

use serde::{Deserialize, Serialize};

use crate::Environment::TestProvider::TestRunStatus;

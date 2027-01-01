//! # LibraryMountain::Environment::Runtime::TestProvider::TestRunStatus: test lifecycle status enum
//!
//! ## Contract
//!
//! - `TestProviderTestRunStatusEnumType` has the variants `Queued`, `Running`, `Passed`, `Failed`, `Skipped`
//!   and `Errored`; a run moves from `Queued` to `Running` to one terminal
//!   state.
//!
//! ## Limits
//!
//! - Nothing at this level: plain serializable enum; no transition is enforced
//!   by the type or by this file.

/// Lifecycle state of a test run or individual test result.
///
/// Transition: Queued → Running → one of the terminal states
/// (Passed, Failed, Skipped, Errored).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TestProviderTestRunStatusEnumType {

	/// Test is queued and awaiting execution.
	Queued,

	/// Test is currently executing.
	Running,

	/// Test passed without errors.
	Passed,

	/// Test failed (assertion failure).
	Failed,

	/// Test was skipped (e.g. due to a filter).
	Skipped,

	/// Test encountered an error during setup or execution.
	Errored,
}

use serde::{Deserialize, Serialize};

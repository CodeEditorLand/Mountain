//! # CreateEffectForRequest::MainThread::Families::MainThreadTesting::Matches: testing family predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for the MainThread testing methods
//!   (`registerTestController`, `unregisterTestController`, `updateController`,
//!   `publishTestRunProfile`, `removeTestProfile`, `updateTestRunConfig`,
//!   `runTests`, `startedExtensionTestRun`, `finishedExtensionTestRun`,
//!   `startedTestRunTask`, `finishedTestRunTask`, `applyTestRunUpdates`,
//!   `appendOutputToRun`, `appendCoverage`, `appendTestMessagesInRun`,
//!   `updateTestStateInRun`, `addTestsToRun`, `markTestRetired`, `publishDiff`,
//!   `subscribeToDiffs`, `unsubscribeFromDiffs` and `getCoverageDetails`, plus
//!   the standalone Mountain cancel command `cancelExtensionTestRun`).
//!
//! ## Limits
//!
//! - Reads only the fixed testing method set; no effect construction.

/// Returns whether `MethodName` belongs to the testing family.
pub fn Fn(MethodName:&str) -> bool {

	matches!(
		MethodName,

		"registerTestController"
			| "unregisterTestController"
			| "updateController"
			| "publishTestRunProfile"
			| "removeTestProfile"
			| "updateTestRunConfig"
			| "runTests"
			| "startedExtensionTestRun"
			| "finishedExtensionTestRun"
			| "startedTestRunTask"
			| "finishedTestRunTask"
			| "applyTestRunUpdates"
			| "appendOutputToRun"
			| "appendCoverage"
			| "appendTestMessagesInRun"
			| "updateTestStateInRun"
			| "addTestsToRun"
			| "markTestRetired"
			| "publishDiff"
			| "subscribeToDiffs"
			| "unsubscribeFromDiffs"
			| "getCoverageDetails"
			| "cancelExtensionTestRun"
	)
}

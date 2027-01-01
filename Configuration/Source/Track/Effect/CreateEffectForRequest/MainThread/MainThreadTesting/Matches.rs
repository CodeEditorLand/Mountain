//! # CreateEffectForRequest::MainThread::Families::MainThreadTesting::Matches: testing family predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true only for the standalone Mountain cancel command
//!   `cancelExtensionTestRun`. Every other testing wire method was refused by
//!   the generated MainThread ownership gate (`MountainForward=false`) and
//!   removed from this predicate.
//!
//! ## Limits
//!
//! - Reads only the fixed live method set; no effect construction.

/// Returns whether `MethodName` belongs to the testing family.
pub fn Fn(MethodName: &str) -> bool {
	matches!(MethodName, "cancelExtensionTestRun")
}

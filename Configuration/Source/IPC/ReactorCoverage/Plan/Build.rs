//! # LibraryMountain::IPC::ReactorCoverage::Plan::Build: build the coverage plan
//!
//! ## Contract
//!
//! - `Fn()` MUST build a `CoveragePlan` from `Rules::Build::Fn()`, available
//!   ids from `Plan::Available::Fn()`, fallback `Decision::Unavailable`,
//!   fallback reason `"no coverage rule matched"` and fallback confidence
//!   `Confidence::Speculative`.
//!
//! ## Limits
//!
//! - Pure assembly; callers that need the process-wide instance use
//!   `Plan::Current::Fn()`.

/// Build a fresh coverage plan for the current build.
pub fn Fn() -> CoveragePlan {
	CoveragePlan::new(
		Policy::new(Rules::Build::Fn(), Decision::Unavailable)
			.with_fallback_reason("no coverage rule matched")
			.with_fallback_confidence(Confidence::Speculative),
		&Plan::Available::Fn(),
	)
}

use Reactor::Coverage::Confidence::Confidence;
use Reactor::Coverage::CoveragePlan::CoveragePlan;
use Reactor::Coverage::Decision::Decision;
use Reactor::Coverage::Policy::Policy;

use crate::IPC::ReactorCoverage::{Plan, Rules};

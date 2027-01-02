//! # LibraryMountain::IPC::ReactorConformance::Providers::SharedRuntime: process-wide provider runtime check
//!
//! ## Contract
//!
//! - `Checks(Family)` builds the single `Providers::SharedRuntime` check
//!   `shared-runtime-delivers-monotonically` on endpoint
//!   `"Providers::SharedRuntime"` and the supplied family.
//! - `Runtime::Shared()` is checked as the process-wide singleton that delivers
//!   through its proactor with monotonic counters.
//!
//! ## Limits
//!
//! - The shared process-wide runtime is exercised with monotonic counter bounds
//!   because other suites may run concurrently in the same process.

pub mod Delivery;

/// Builds the shared provider runtime check.
pub fn Checks(Family: &str) -> Vec<Conformance_Check> {
	let Endpoint = "Providers::SharedRuntime";

	vec![Delivery::Fn(Endpoint, Family)]
}

use Reactor::Conformance::Check::Check as Conformance_Check;
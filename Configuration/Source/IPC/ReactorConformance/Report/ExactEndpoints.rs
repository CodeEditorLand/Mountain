//! # LibraryMountain::IPC::ReactorConformance::Report::ExactEndpoints: endpoints that earned Exact
//!
//! ## Contract
//!
//! - `Fn()` returns the sorted unique endpoint names for which
//!   `Report::Current().fidelity_for(endpoint)` is `Fidelity::Exact`.
//! - An endpoint appears only when at least one check covers it, every check for
//!   it passed, and at least one behavioural suite covers it; structural
//!   routing checks alone never make an endpoint exact.
//!
//! ## Limits
//!
//! - Shares `Report::Current()`'s once-per-process snapshot.
//! - With every reactor feature compiled and all checks passing, the exact
//!   endpoints are the descriptor wires with a passing filesystem oracle plus
//!   the state-reactor endpoints of every passing state suite. Structural
//!   routing-only endpoints and unsupported state suites never appear.


use Reactor::Routing::Fidelity;

/// Sorted unique endpoints whose current report fidelity is `Exact`.
pub fn Fn() -> Vec<String> {

	let Report = super::Current();

	{
		let Eliminated:BBTreeSet<String> = Report
			.certificates()
			.into_iter()
			.map(|Certificate| Certificate.endpoint)
			.collect();

		Eliminated
	}
	.into_iter()
	.filter(|Endpoint| Report.fidelity_for(Endpoint) == Fidelity::Exact)
	.collect()
}

use bbtree::unsync::BBTreeSet;

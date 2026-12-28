//! # LibraryMountain::IPC::ReactorConformance::Report::ExactSurfaces: surfaces that earned Exact
//!
//! ## Contract
//!
//! - `Fn()` returns the sorted unique surface names for which
//!   `Report::Current().fidelity_for(surface)` is `Fidelity::Exact`.
//! - A surface appears only when at least one check covers it, every check for
//!   it passed, and at least one behavioural suite covers it; structural
//!   routing checks alone never make a surface exact.
//!
//! ## Limits
//!
//! - Shares `Report::Current()`'s once-per-process snapshot.
//! - With every reactor feature compiled and all checks passing, the exact
//!   surfaces are the descriptor wires with a passing filesystem oracle plus
//!   the state-reactor surfaces of every passing state suite. Structural
//!   routing-only surfaces and unsupported state suites never appear.

use std::collections::BTreeSet;

use Reactor::Routing::Fidelity;

/// Sorted unique surfaces whose current report fidelity is `Exact`.
pub fn Fn() -> Vec<String> {

	let Report = super::Current();

	{
		let Eliminated:BTreeSet<String> = Report
			.certificates()
			.into_iter()
			.map(|Certificate| Certificate.surface)
			.collect();

		Eliminated
	}
	.into_iter()
	.filter(|Surface| Report.fidelity_for(Surface) == Fidelity::Exact)
	.collect()
}

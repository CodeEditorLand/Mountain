//! # LibraryMountain::IPC::ReactorConformance::Report: current conformance report and certificate views
//!
//! ## Contract
//!
//! - `Fn()` builds a fresh `Reactor::Conformance::Report` from
//!   `Filesystem::Fn()`, `Routing::Fn()` and every state-reactor suite from
//!   `State::Suites()`, in that order. Each call reruns the suites, so
//!   filesystem checks always observe a new temporary directory and state
//!   checks always observe fresh reactor handles.
//! - `Current()` builds that report once per process behind `OnceLock` and
//!   returns the shared reference.
//! - `Certificates::Fn()` returns `Current().certificates()`;
//!   `ExactSurfaces::Fn()` returns the sorted unique surfaces whose
//!   `fidelity_for` is `Fidelity::Exact`.
//!
//! ## Limits
//!
//! - `Current()` is a snapshot of the first run in this process; use `Fn()` for
//!   a fresh observation.
//! - Only surfaces covered by a passing behavioural suite and with every check
//!   passing appear in `ExactSurfaces::Fn()`.

use std::sync::OnceLock;

use Reactor::Conformance::Report as Conformance_Report;

pub mod Certificates;

pub mod ExactSurfaces;

/// Builds a fresh conformance report from the filesystem, routing and
/// state-reactor suites.
pub fn Fn() -> Conformance_Report {
	let mut Suites = vec![super::Filesystem::Fn(), super::Routing::Fn()];

	Suites.extend(super::State::Suites());

	Conformance_Report::new(Suites)
}

/// Builds the conformance report once per process and returns the shared
/// reference.
pub fn Current() -> &'static Conformance_Report {
	static CURRENT:OnceLock<Conformance_Report> = OnceLock::new();

	CURRENT.get_or_init(Fn)
}

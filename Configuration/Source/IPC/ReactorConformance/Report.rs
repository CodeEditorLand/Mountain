//! # LibraryMountain::IPC::ReactorConformance::Report: current conformance report and certificate views
//!
//! ## Contract
//!
//! - `Fn()` builds a fresh `Reactor::Conformance::Report` from
//!   `Filesystem::Fn()`, `Routing::Fn()`, every state-reactor suite from
//!   `State::Suites()` and the VS Code-derived oracle suites from
//!   `VSCode::Suites()`, then `DomainCommands::Fn()`, `Providers::Fn()` and
//!   `RPC::Fn()`, in that order. Each call reruns the suites, so filesystem
//!   checks always observe a new temporary directory and state checks always
//!   observe fresh reactor handles. `VSCode::GapSuites()` is intentionally
//!   excluded: it is the historical gap inventory, every entry delegates to the
//!   real oracle check it maps to (re-emitting its verdict), and it is not a
//!   certification of its own.
//! - `Current()` builds that report once per process behind `OnceLock` and
//!   returns the shared reference.
//! - `Certificates::Fn()` returns `Current().certificates()`;
//!   `ExactEndpoints::Fn()` returns the sorted unique endpoints whose
//!   `fidelity_for` is `Fidelity::Exact`.
//! - `Export::Rows()` builds deterministic typed
//!   `Store::Derived::Kind::ReactorConformanceCertificate` rows of
//!   `Current().certificates()`, the report summary and the exact endpoints;
//!   `Export::Write` publishes them to a chosen redb store path and
//!   `Export::Write_Requested()` publishes them to the build-local
//!   `Target/Knowledge.redb` only when `LAND_CONFORMANCE_WRITE=1`.
//!
//! ## Limits
//!
//! - `Current()` is a snapshot of the first run in this process; use `Fn()` for
//!   a fresh observation.
//! - Only endpoints covered by a passing behavioural suite and with every check
//!   passing appear in `ExactEndpoints::Fn()`.
//! - The exported rows are evidence of the compiled report, not an independent
//!   oracle, and depend on the compiled feature set.

use std::sync::OnceLock;

use Reactor::Conformance::Report as Conformance_Report;

pub mod Certificates;

pub mod ExactEndpoints;

pub mod Export;

/// Builds a fresh conformance report from the filesystem, routing,
/// state-reactor, VS Code oracle, domain-command, provider and RPC suites.
pub fn Fn() -> Conformance_Report {

	let mut Suites = vec![super::Filesystem::Fn(), super::Routing::Fn()];

	Suites.extend(super::State::Suites());

	Suites.extend(super::VSCode::Suites());

	Suites.push(super::DomainCommands::Fn());

	Suites.push(super::Providers::Fn());

	Suites.push(super::RPC::Fn());

	Conformance_Report::new(Suites)
}

/// Builds the conformance report once per process and returns the shared
/// reference.
pub fn Current() -> &'static Conformance_Report {

	static CURRENT:OnceLock<Conformance_Report> = OnceLock::new();

	CURRENT.get_or_init(Fn)
}

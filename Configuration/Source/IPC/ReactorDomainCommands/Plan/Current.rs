//! # LibraryMountain::IPC::ReactorDomainCommands::Plan::Current: process-wide default plan
//!
//! ## Contract
//!
//! - `Fn()` lazily assembles `Plan::assemble(Requirements::Fn(),
//!   Available::Fn())` once and returns the same `&'static
//!   Reactor::Capability::Plan` afterwards.
//!
//! ## Limits
//!
//! - Immutable for the process lifetime; tests override through
//!   `Dispatch::TryWithPlan::Fn` with a locally assembled plan.

/// Returns the process-wide default plan for the compiled non-file command
/// table.
pub fn Fn() -> &'static Reactor::Capability::Plan {

	static CURRENT:LazyLock<Reactor::Capability::Plan> = LazyLock::new(|| {
		Reactor::Capability::Plan::assemble(
			&super::Requirements::Fn(),

			&super::Available::Fn(),
		)
	});

	&CURRENT
}

use std::sync::LazyLock;

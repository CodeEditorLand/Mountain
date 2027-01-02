//! # LibraryMountain::IPC::CommandRuntime::Plan::Current: process-wide default plan per slice
//!
//! ## Contract
//!
//! - `Fn::<S>()` lazily assembles `Plan::assemble(Requirements::Fn::<S>(),
//!   Available::Fn::<S>())` once per slice and returns the same `&'static
//!   Reactor::Capability::Plan` afterwards.
//! - A slice whose Cargo feature is not compiled returns one shared empty plan.
//!
//! ## Limits
//!
//! - Immutable for the process lifetime; tests override through
//!   `Dispatch::TryWithPlan::Fn::<S>` with a locally assembled plan.

/// Returns the process-wide default plan for the compiled descriptor slice.
pub fn Fn<S: Slice::Trait>() -> &'static Reactor::Capability::Plan::Plan {
	match S::Selector {
		Slice::Enum::File => File(),

		Slice::Enum::Domain => Domain(),
	}
}

#[cfg(feature = "ReactorCommands")]
fn File() -> &'static Reactor::Capability::Plan::Plan {
	static CURRENT: LazyLock<Reactor::Capability::Plan::Plan> = LazyLock::new(|| {
		Reactor::Capability::Plan::Plan::assemble(
			&super::Requirements::Fn::<Slice::File>(),
			&super::Available::Fn::<Slice::File>(),
		)
	});

	&CURRENT
}

#[cfg(not(feature = "ReactorCommands"))]
fn File() -> &'static Reactor::Capability::Plan::Plan { Disabled() }

#[cfg(feature = "ReactorDomainCommands")]
fn Domain() -> &'static Reactor::Capability::Plan::Plan {
	static CURRENT: LazyLock<Reactor::Capability::Plan::Plan> = LazyLock::new(|| {
		Reactor::Capability::Plan::Plan::assemble(
			&super::Requirements::Fn::<Slice::Domain>(),
			&super::Available::Fn::<Slice::Domain>(),
		)
	});

	&CURRENT
}

#[cfg(not(feature = "ReactorDomainCommands"))]
fn Domain() -> &'static Reactor::Capability::Plan::Plan { Disabled() }

#[cfg(not(all(
	feature = "ReactorCommands",
	feature = "ReactorDomainCommands"
)))]
fn Disabled() -> &'static Reactor::Capability::Plan::Plan {
	static EMPTY: LazyLock<Reactor::Capability::Plan::Plan> = LazyLock::new(|| {
		Reactor::Capability::Plan::Plan::assemble(
			&[] as &[Reactor::Capability::Requirement::Requirement],
			&Reactor::Capability::CapabilitySet::CapabilitySet::new(),
		)
	});

	&EMPTY
}

use std::sync::LazyLock;

use super::super::Slice;
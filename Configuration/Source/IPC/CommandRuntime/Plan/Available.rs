//! # LibraryMountain::IPC::CommandRuntime::Plan::Available: registered native capabilities
//!
//! ## Contract
//!
//! - `Fn::<S>()` returns a `CapabilitySet` holding the capability id of every
//!   compiled descriptor row of slice `S` whose native implementation is
//!   registered in `Runtime::Execute`.
//!
//! ## Limits
//!
//! - Registration is compile-time availability only. Rows whose descriptor
//!   context need is `Runtime`, `ApplicationHandle` or `RuntimeAndHandle` still
//!   require a satisfying `ExecutionContext` at dispatch time; the plan lists
//!   their capability as available because the implementation is compiled and
//!   wired.

/// Returns the capability ids whose native implementations are registered.
pub fn Fn<S: Slice::Trait>() -> Reactor::Capability::CapabilitySet::CapabilitySet {
	let mut Available = Reactor::Capability::CapabilitySet::CapabilitySet::new();

	for Descriptor in S::Descriptors() {
		Available.insert(Descriptor.capability);
	}

	Available
}

use super::super::Slice;
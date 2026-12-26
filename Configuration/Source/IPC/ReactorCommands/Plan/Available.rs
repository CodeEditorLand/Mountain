//! # LibraryMountain::IPC::ReactorCommands::Plan::Available: registered native capabilities
//!
//! ## Contract
//!
//! - `Fn()` returns a `CapabilitySet` holding the capability id of every
//!   compiled descriptor row whose native handler is registered in
//!   `Runtime::Execute`.
//!
//! ## Limits
//!
//! - Under `ReactorCommands` all six descriptor rows are registered, so the set
//!   holds `file.exists`, `file.read`, `file.readdir`, `file.realpath`,
//!   `file.stat` and `file.write`. Tests remove ids from a clone of this set to
//!   simulate a missing implementation.

/// Returns the capability ids whose native implementations are registered.
pub fn Fn() -> Reactor::Capability::CapabilitySet {
	let mut Available = Reactor::Capability::CapabilitySet::new();

	for Descriptor in super::super::Descriptor::All::Fn() {
		Available.insert(Descriptor.capability);
	}

	Available
}

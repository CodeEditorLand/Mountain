//! # LibraryMountain::IPC::CommandDescriptor::Find: look up a descriptor by wire
//!
//! ## Contract
//!
//! - `Fn(wire)` binary-searches every compiled descriptor slice
//!   (`All::File::Fn()` and `All::Domain::Fn()`) and returns the descriptor for
//!   an exact wire match or `None`.
//!
//! ## Limits
//!
//! - Strict ascending wire order, `wire == channel.AsStr()` and the lane
//!   derivation from `channel.Priority()` are const-evaluated by
//!   `Expand::Valid` in `All.rs`, so a drifting row fails compilation instead
//!   of silently missing a binary-search lookup.

/// Finds the descriptor for a wire method string, or `None` when unsupported.
pub fn Fn(Wire: &str) -> Option<&'static CommandDescriptor::CommandDescriptor> {
	#[cfg(feature = "ReactorCommands")]
	if let Some(Descriptor) = Find_In(super::All::File::Fn(), Wire) {
		return Some(Descriptor);
	}

	#[cfg(feature = "ReactorDomainCommands")]
	if let Some(Descriptor) = Find_In(super::All::Domain::Fn(), Wire) {
		return Some(Descriptor);
	}

	None
}

/// Binary-searches one sorted descriptor slice by wire.
fn Find_In(
	Descriptors: &'static [CommandDescriptor::CommandDescriptor],

	Wire: &str,
) -> Option<&'static CommandDescriptor::CommandDescriptor> {
	Descriptors
		.binary_search_by(|Descriptor| Descriptor.wire.cmp(Wire))
		.ok()
		.map(|Index| &Descriptors[Index])
}

use super::CommandDescriptor;

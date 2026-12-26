//! # LibraryMountain::IPC::ReactorDomainCommands::Descriptor::Find: look up a descriptor by wire
//!
//! ## Contract
//!
//! - `Fn(wire)` binary-searches the `All::Fn()` table, which MUST be sorted by
//!   wire, and returns the descriptor for an exact wire match or `None`.
//!
//! ## Limits
//!
//! - A table that drifts out of sorted order makes lookups miss; the
//!   `DescriptorsMatchChannels` test asserts strict ascending order.

/// Finds the descriptor for a wire method string, or `None` when unsupported.
pub fn Fn(Wire:&str) -> Option<&'static CommandDescriptor::Struct> {
	let Descriptors = All::Fn();

	Descriptors
		.binary_search_by(|Descriptor| Descriptor.wire.cmp(Wire))
		.ok()
		.map(|Index| &Descriptors[Index])
}

use super::{All, CommandDescriptor};

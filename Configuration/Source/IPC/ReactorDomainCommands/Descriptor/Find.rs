//! # LibraryMountain::IPC::ReactorDomainCommands::Descriptor::Find: look up a descriptor by wire
//!
//! ## Contract
//!
//! - `Fn(wire)` binary-searches the `All::Fn()` table, which MUST be sorted by
//!   wire, and returns the descriptor for an exact wire match or `None`.
//!
//! ## Limits
//!
//! - Strict ascending wire order, `wire == channel.AsStr()` and the lane
//!   derivation from `channel.Priority()` are const-evaluated by
//!   `Expand::Valid` in `All.rs`, so a drifting row fails compilation instead
//!   of silently missing a binary-search lookup. `DescriptorsMatchChannels`
//!   derives its expected metadata from the same canonical facts and
//!   `Rows::ROWS` source rows; it no longer keeps a mirrored table.

/// Finds the descriptor for a wire method string, or `None` when unsupported.
pub fn Fn(Wire:&str) -> Option<&'static CommandDescriptor::Struct> {

	let Descriptors = All::Fn();

	Descriptors
		.binary_search_by(|Descriptor| Descriptor.wire.cmp(Wire))
		.ok()
		.map(|Index| &Descriptors[Index])
}

use super::{All, CommandDescriptor};

//! # LibraryMountain::IPC::ReactorCoverage::Shape::Priority: known wire scheduling lane
//!
//! ## Contract
//!
//! - `Fn(command)` MUST return the `Priority` lane of the known Common channel
//!   for `command`, or `None` when the wire is not registered.
//!
//! ## Limits
//!
//! - Derived from `Common::IPC::Channel::Enum::Priority`; no lane table is
//!   duplicated here.

use Common::IPC::Channel::Priority::ChannelPriorityEnum as Lane;

/// Return the scheduling lane of a known wire, or `None`.
pub fn Fn(command: &str) -> Option<Lane> {
	super::Known::Fn(command).map(|channel| channel.Priority())
}

//! # LibraryMountain::IPC::ReactorCoverage::Shape::Flags: metadata flags for one command
//!
//! ## Contract
//!
//! - `Fn(command)` MUST set `KNOWN` when `Shape::Known::Fn` recognizes the
//!   wire, `HIGH_PRIORITY` or `LOW_PRIORITY` from `Shape::Priority::Fn` when
//!   applicable, exactly one of `NOTIFICATION`/`REQUEST` from
//!   `IPC::Notification::Fn`, and `EXTENSION_HOST` when
//!   `Shape::Claim::IsExtHostOwned` is true.
//!
//! ## Limits
//!
//! - Derived only from the method string and the read-only Common/EffectClaims
//!   tables; arguments are never inspected.

use Reactor::Coverage::Flags::Flags;
use Common::IPC::Channel::Priority::ChannelPriorityEnum as Lane;

/// Build the metadata flags for `command`.
pub fn Fn(command: &str) -> Flags {
	let mut flags = Flags::EMPTY;

	if super::Known::Fn(command).is_some() {
		flags.insert(Flags::KNOWN);
	}

	match super::Priority::Fn(command) {
		Some(Lane::High) => flags.insert(Flags::HIGH_PRIORITY),

		Some(Lane::Low) => flags.insert(Flags::LOW_PRIORITY),

		_ => {},
	}

	if crate::IPC::Notification::Fn(command) {
		flags.insert(Flags::NOTIFICATION);
	} else {
		flags.insert(Flags::REQUEST);
	}

	if super::Claim::IsExtHostOwned(command) {
		flags.insert(Flags::EXTENSION_HOST);
	}

	flags
}
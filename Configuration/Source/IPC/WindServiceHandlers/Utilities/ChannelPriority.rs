//! # Mountain::IPC::WindServiceHandlers::Utilities::ChannelPriority
//!
//! ## What this is
//!
//! Maps a wire command string to an Echo scheduler lane via the Common
//! `Channel` registry's `Priority()` accessor.
//!
//! ## What it refuses
//!
//! - Unknown commands: fall back to `Priority::Normal` so unclassified callers
//!   do not starve the high-priority queue.

use Echo::Task::Priority::Enum as EchoPriority;

pub fn Fn(Command:&str) -> EchoPriority {
	use std::str::FromStr;

	match Common::IPC::Channel::Enum::from_str(Command) {
		Ok(Channel) => {
			match Channel.Priority() {
				Common::IPC::Channel::Priority::Enum::High => {
					EchoPriority::High
				},

				Common::IPC::Channel::Priority::Enum::Normal => {
					EchoPriority::Normal
				},

				Common::IPC::Channel::Priority::Enum::Low => {
					EchoPriority::Low
				},
			}
		},

		Err(_) => EchoPriority::Normal,
	}
}

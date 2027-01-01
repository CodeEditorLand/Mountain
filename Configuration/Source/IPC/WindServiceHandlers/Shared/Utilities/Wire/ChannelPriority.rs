//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::ChannelPriority: command lane
//!
//! ## Contract
//!
//! - `Fn(Command: &str) -> EchoPriority`: parses `Command` with
//!   `Common::IPC::Channel::Enum::from_str` and maps the channel's `Priority()`
//!   (`High`/`Normal`/`Low`) to the matching Echo priority.
//! - Refuses an unknown command by returning `EchoPriority::Normal` (mechanism:
//!   `match` on `Result::Err`).
//!
//! ## Limits
//!
//! - An unknown command is indistinguishable from a command whose channel
//!   priority is `Normal`.

/// Maps a wire command to its Echo scheduler priority.
pub fn Fn(Command: &str) -> EchoPriority {
	use std::str::FromStr;

	match Common::IPC::Channel::Enum::from_str(Command) {
		Ok(Channel) => {
			match Channel.Priority() {
				Common::IPC::Channel::Priority::ChannelPriorityEnum::High => {
					EchoPriority::High
				},

				Common::IPC::Channel::Priority::ChannelPriorityEnum::Normal => {
					EchoPriority::Normal
				},

				Common::IPC::Channel::Priority::ChannelPriorityEnum::Low => {
					EchoPriority::Low
				},
			}
		},

		Err(_) => EchoPriority::Normal,
	}
}

use Echo::Task::Priority::TaskPriorityEnum as EchoPriority;

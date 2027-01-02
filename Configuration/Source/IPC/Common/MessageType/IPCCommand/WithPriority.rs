//! # LibraryMountain::IPC::Common::MessageType::IPCCommand::WithPriority: set the command priority

impl MessageTypeIPCCommandRow {
	/// Set the command priority.
	pub fn WithPriority(
		mut self,

		Priority: MessagePriority::MessageTypeMessagePriorityEnumType,
	) -> Self {
		self.Priority = Priority;

		self
	}
}

use super::*;

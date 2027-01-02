//! # LibraryMountain::IPC::Common::MessageType::IPCMessage::WithPriority: set the message priority

impl MessageTypeIPCMessage {
	/// Set the message priority.
	pub fn WithPriority(
		mut self,

		Priority: MessagePriority::MessageTypeMessagePriorityEnumType,
	) -> Self {
		self.Priority = Priority;

		self
	}
}

use super::*;

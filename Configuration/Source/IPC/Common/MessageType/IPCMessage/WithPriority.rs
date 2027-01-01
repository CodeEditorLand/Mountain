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

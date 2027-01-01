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

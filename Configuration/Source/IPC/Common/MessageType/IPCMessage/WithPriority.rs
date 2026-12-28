impl Struct {

	/// Set the message priority.
	pub fn WithPriority(mut self, Priority:MessagePriority::Enum) -> Self {
		self.Priority = Priority;

		self
	}
}

use super::*;

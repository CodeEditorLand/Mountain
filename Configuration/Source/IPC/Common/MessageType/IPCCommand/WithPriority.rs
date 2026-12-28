impl Struct {

	/// Set the command priority.
	pub fn WithPriority(mut self, Priority:MessagePriority::Enum) -> Self {
		self.Priority = Priority;

		self
	}
}

use super::*;

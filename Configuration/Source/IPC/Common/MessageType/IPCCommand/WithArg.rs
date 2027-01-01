impl MessageTypeIPCCommandRow {

	/// Append one positional argument.
	pub fn WithArg(mut self, Argument:impl Into<String>) -> Self {
		self.Args.push(Argument.into());

		self
	}
}

use super::*;

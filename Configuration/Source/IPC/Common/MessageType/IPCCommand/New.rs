impl MessageTypeIPCCommandRow {

	/// Build a `Request` command with `Normal` priority and empty arguments.
	pub fn new(Command:impl Into<String>) -> Self {
		Self {
			Args:Vec::new(),

			Command:Command.into(),

			Kind:Enum::MessageTypeIPCCommandEnum::Request,

			Params:BBTreeMap::new(),

			Priority:MessagePriority::MessageTypeMessagePriorityEnumType::Normal,
		}
	}
}

use super::*;

use bbtree::unsync::BBTreeMap;

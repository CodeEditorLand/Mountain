impl Struct {
	/// Build a `Request` command with `Normal` priority and empty arguments.
	pub fn new(Command:impl Into<String>) -> Self {
		Self {
			Args:Vec::new(),

			Command:Command.into(),

			Kind:Enum::Enum::Request,

			Params:BBTreeMap::new(),

			Priority:MessagePriority::Enum::Normal,
		}
	}
}

use super::*;

use bbtree::unsync::BBTreeMap;

impl RegistryReplyRow {
	/// A reply with no events.
	pub fn Plain(Value: Value) -> Self { Self { Value, Events: Vec::new() } }
}

use super::*;

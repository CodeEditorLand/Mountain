//! # LibraryMountain::IPC::Common::MessageType::IPCMessage::New: build a message with a fresh UUID, `null` payload, no correlation id and `Normal` priority

impl MessageTypeIPCMessage {
	/// Build a message with a fresh UUID, `null` payload, no correlation id
	/// and `Normal` priority.
	pub fn new(Command: impl Into<String>) -> Self {
		Self {
			Command: Command.into(),

			CorrelationID: None,

			ID: Hosted::Identity::UUID::Mint(),

			Payload: serde_json::Value::Null,

			Priority:
				MessagePriority::MessageTypeMessagePriorityEnumType::Normal,

			Timestamp: chrono::Utc::now().timestamp_millis() as u64,
		}
	}
}

use super::*;

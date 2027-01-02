//! # LibraryMountain::IPC::Common::MessageType::IPCMessage::WithPayload: replace the payload

impl MessageTypeIPCMessage {
	/// Replace the payload.
	pub fn WithPayload(mut self, Payload: serde_json::Value) -> Self {
		self.Payload = Payload;

		self
	}
}

use super::*;

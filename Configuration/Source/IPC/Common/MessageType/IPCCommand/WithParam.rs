//! # LibraryMountain::IPC::Common::MessageType::IPCCommand::WithParam: insert or replace one named parameter

impl MessageTypeIPCCommandRow {
	/// Insert or replace one named parameter.
	pub fn WithParam(
		mut self,

		Key: impl Into<String>,

		Value: serde_json::Value,
	) -> Self {
		self.Params.insert(Key.into(), Value);

		self
	}
}

use super::*;

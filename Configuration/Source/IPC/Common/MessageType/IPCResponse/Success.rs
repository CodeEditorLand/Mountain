//! # LibraryMountain::IPC::Common::MessageType::IPCResponse::Success: build a success response for `CorrelationID` with `Data`

impl MessageTypeIPCResponse {
	/// Build a success response for `CorrelationID` with `Data`.
	pub fn Success(
		CorrelationID: impl Into<String>,

		Data: serde_json::Value,
	) -> Self {
		Self {
			CorrelationID: CorrelationID.into(),

			Data,

			Error: None,

			Success: true,

			Timestamp: chrono::Utc::now().timestamp_millis() as u64,
		}
	}
}

use super::*;

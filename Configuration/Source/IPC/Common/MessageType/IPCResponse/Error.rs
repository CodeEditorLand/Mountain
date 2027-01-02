//! # LibraryMountain::IPC::Common::MessageType::IPCResponse::Error: build a failure response for `CorrelationID` with `Error` text

impl MessageTypeIPCResponse {
	/// Build a failure response for `CorrelationID` with `Error` text.
	pub fn Error(
		CorrelationID: impl Into<String>,

		Error: impl Into<String>,
	) -> Self {
		Self {
			CorrelationID: CorrelationID.into(),

			Data: serde_json::Value::Null,

			Error: Some(Error.into()),

			Success: false,

			Timestamp: chrono::Utc::now().timestamp_millis() as u64,
		}
	}
}

use super::*;

//! # LibraryMountain::IPC::Common::MessageType::IPCCommand::WithCancel: mark this command as the cancellation of `CorrelationID`

impl MessageTypeIPCCommandRow {
	/// Mark this command as the cancellation of `CorrelationID`. The id is
	/// the one already assigned to the in-flight request - no new id is
	/// minted. Callers that lack an id simply leave `Kind` as `Request`.
	pub fn WithCancel(mut self, CorrelationID: impl Into<String>) -> Self {
		self.Kind = Enum::MessageTypeIPCCommandEnum::Cancel {
			CorrelationID: CorrelationID.into(),
		};

		self
	}
}

use super::*;

//! # LibraryMountain::IPC::Common::MessageType::IPCCommand::Enum::CorrelationID: the existing correlation id carried by a `Cancel` variant

impl MessageTypeIPCCommandEnum {
	/// The existing correlation id carried by a `Cancel` variant.
	pub fn CorrelationID(&self) -> Option<&str> {
		match self {
			Self::Request => None,

			Self::Cancel { CorrelationID } => Some(CorrelationID.as_str()),
		}
	}
}

use super::*;

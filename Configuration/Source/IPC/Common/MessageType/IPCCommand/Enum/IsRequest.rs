//! # LibraryMountain::IPC::Common::MessageType::IPCCommand::Enum::IsRequest: true only for the implicit normal form; used by serde to keep the `Kind` key off the wire for normal requests

impl MessageTypeIPCCommandEnum {
	/// True only for the implicit normal form; used by serde to keep the
	/// `Kind` key off the wire for normal requests.
	pub fn IsRequest(&self) -> bool { matches!(self, Self::Request) }
}

use super::*;

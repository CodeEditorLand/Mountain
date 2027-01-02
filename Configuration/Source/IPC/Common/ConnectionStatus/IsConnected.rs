//! # LibraryMountain::IPC::Common::ConnectionStatus::IsConnected: check if connection is currently active

impl CommonConnectionStatus {
	/// Check if connection is currently active
	pub fn IsConnected(&self) -> bool {
		self.state
			== ConnectionState::ConnectionStatusConnectionState::Connected
	}
}

use super::*;

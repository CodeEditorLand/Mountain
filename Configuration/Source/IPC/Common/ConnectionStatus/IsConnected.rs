impl CommonConnectionStatus {
	/// Check if connection is currently active
	pub fn IsConnected(&self) -> bool {
		self.state
			== ConnectionState::ConnectionStatusConnectionState::Connected
	}
}

use super::*;

//! # LibraryMountain::IPC::Common::ConnectionStatus::IsHealthy: check whether the state is `Connected` or `Connecting`

impl CommonConnectionStatus {
	/// Check whether the state is `Connected` or `Connecting`.
	pub fn IsHealthy(&self) -> bool {
		matches!(
			self.state,
			ConnectionState::ConnectionStatusConnectionState::Connected
				| ConnectionState::ConnectionStatusConnectionState::Connecting
		)
	}
}

use super::*;

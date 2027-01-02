//! # LibraryMountain::IPC::Common::ConnectionStatus::CurrentStateDuration: get the duration the connection has been in its current state

impl CommonConnectionStatus {
	/// Get the duration the connection has been in its current state
	pub fn CurrentStateDuration(&self) -> Duration {
		self.Clock.Uptime().saturating_sub(self.state_since)
	}
}

use Hosted::Time::Clock::Clock as _;

use super::*;

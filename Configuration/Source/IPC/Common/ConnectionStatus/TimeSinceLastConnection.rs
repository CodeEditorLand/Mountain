//! # LibraryMountain::IPC::Common::ConnectionStatus::TimeSinceLastConnection: duration since `last_connected`, or `None` if never connected

impl CommonConnectionStatus {
	/// Duration since `last_connected`, or `None` if never connected.
	pub fn TimeSinceLastConnection(&self) -> Option<Duration> {
		self.last_connected.map(|t| self.Clock.Uptime().saturating_sub(t))
	}
}

use Hosted::Time::Clock::Clock as _;

use super::*;

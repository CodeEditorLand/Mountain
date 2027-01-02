//! # LibraryMountain::IPC::Common::ConnectionStatus::New: create a default status: `Disconnected`, zero attempts, zero uptime

impl CommonConnectionStatus {
	/// Create a default status: `Disconnected`, zero attempts, zero uptime.
	pub fn new() -> Self { Self::default() }

	/// Create a default status over an injected monotonic clock.
	pub fn With_Clock(Clock: Arc<dyn Hosted::Time::Clock::Clock>) -> Self {
		Self {
			Clock,

			connection_attempts: 0,

			last_connected: None,

			last_disconnected: None,

			last_error: None,

			state:
				ConnectionState::ConnectionStatusConnectionState::Disconnected,

			state_since: Duration::ZERO,

			total_uptime: Duration::ZERO,
		}
	}
}

use super::*;

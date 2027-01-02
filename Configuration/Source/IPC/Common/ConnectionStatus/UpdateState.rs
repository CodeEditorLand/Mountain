//! # LibraryMountain::IPC::Common::ConnectionStatus::UpdateState: apply a state transition; ignored when `new_state` equals the current state

impl CommonConnectionStatus {
	/// Apply a state transition; ignored when `new_state` equals the current
	/// state. Leaving `Connected` adds the time since `last_connected` to
	/// `total_uptime`; entering `Connected` sets `last_connected` and
	/// increments `connection_attempts`; entering `Disconnected` or `Failed`
	/// sets `last_disconnected`; `last_error` is replaced on every accepted
	/// transition.
	pub fn UpdateState(
		&mut self,

		new_state: ConnectionState::ConnectionStatusConnectionState,

		error: Option<String>,
	) {
		if new_state != self.state {
			// Track downtime if disconnecting
			if self.state
				== ConnectionState::ConnectionStatusConnectionState::Connected
			{
				match self.last_connected {
					Some(connected_since) => {
						self.total_uptime +=
							self.Clock.Uptime().saturating_sub(connected_since);
					},

					None => {},
				}
			}

			// Update timestamps
			match new_state {
				ConnectionState::ConnectionStatusConnectionState::Connected => {
					self.last_connected = Some(self.Clock.Uptime());

					self.connection_attempts += 1;
				},

				ConnectionState::ConnectionStatusConnectionState::Disconnected
				| ConnectionState::ConnectionStatusConnectionState::Failed => {
					self.last_disconnected = Some(self.Clock.Uptime());
				},

				_ => {},
			}

			self.state = new_state;

			self.state_since = self.Clock.Uptime();

			self.last_error = error;
		}
	}
}

use Hosted::Time::Clock::Clock as _;

use super::*;

impl Struct {

	/// Apply a state transition; ignored when `new_state` equals the current
	/// state. Leaving `Connected` adds the time since `last_connected` to
	/// `total_uptime`; entering `Connected` sets `last_connected` and
	/// increments `connection_attempts`; entering `Disconnected` or `Failed`
	/// sets `last_disconnected`; `last_error` is replaced on every accepted
	/// transition.
	pub fn UpdateState(
		&mut self,

		new_state:ConnectionState::Enum,

		error:Option<String>,
	) {
		if new_state != self.state {
			// Track downtime if disconnecting
			if self.state == ConnectionState::Enum::Connected {
				match self.last_connected {
					Some(connected_since) => {
						self.total_uptime += connected_since.elapsed();
					},

					None => {},
				}
			}

			// Update timestamps
			match new_state {
				ConnectionState::Enum::Connected => {
					self.last_connected = Some(Instant::now());

					self.connection_attempts += 1;
				},

				ConnectionState::Enum::Disconnected
				| ConnectionState::Enum::Failed => {
					self.last_disconnected = Some(Instant::now());
				},

				_ => {},
			}

			self.state = new_state;

			self.state_since = Instant::now();

			self.last_error = error;
		}
	}
}

use super::*;


impl Default for Struct {
	fn default() -> Self {
		Self {
			connection_attempts:0,

			last_connected:None,

			last_disconnected:None,

			last_error:None,

			state:ConnectionState::Enum::Disconnected,

			state_since:Instant::now(),

			total_uptime:Duration::ZERO,
		}
	}
}

use super::*;

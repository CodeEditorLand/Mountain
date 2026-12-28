impl Struct {

	/// Whether the service is operational, heartbeating within 30 s and at
	/// most 10% errors.
	pub fn IsHealthy(&self) -> bool {
		if !self.State.IsOperational() {
			return false;
		}

		match self.LastHeartbeat {
			Some(Heartbeat) => {
				if Heartbeat.elapsed() > Duration::from_secs(30) {
					return false;
				}
			},

			_ => {},
		}

		if self.Performance.ErrorRate() > 0.1 {
			return false;
		}

		true
	}
}

use super::*;

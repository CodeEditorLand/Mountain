//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceInfo::IsHealthy: whether the service is operational, heartbeating within 30 s and at most 10% errors

impl ServiceInfoServiceInfo {
	/// Whether the service is operational, heartbeating within 30 s and at
	/// most 10% errors.
	pub fn IsHealthy(&self) -> bool {
		if !self.State.IsOperational() {
			return false;
		}

		match self.LastHeartbeat {
			Some(Heartbeat) => {
				if self.Clock.Uptime().saturating_sub(Heartbeat)
					> Duration::from_secs(30)
				{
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

use Hosted::Time::Clock::Clock as _;

use super::*;

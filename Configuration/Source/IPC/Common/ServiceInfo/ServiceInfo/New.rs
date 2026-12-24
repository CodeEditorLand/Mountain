impl Struct {

	/// Build a service in `Starting` state with empty counters and no endpoint.
	pub fn new(Name:impl Into<String>, Version:impl Into<String>) -> Self {
		Self {
			Dependencies:Vec::new(),

			Endpoint:None,

			LastHeartbeat:None,

			Name:Name.into(),

			Performance:ServicePerformance::Struct::new(),

			State:ServiceState::Enum::Starting,

			StateSince:Instant::now(),

			Uptime:Duration::ZERO,

			Version:Version.into(),
		}
	}
}

use super::*;

//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceInfo::RecordHeartbeat: record a heartbeat; while `Running`, update `Uptime` from `StateSince`

impl ServiceInfoServiceInfo {
	/// Record a heartbeat; while `Running`, update `Uptime` from `StateSince`.
	pub fn RecordHeartbeat(&mut self) {
		let Now = self.Clock.Uptime();

		self.LastHeartbeat = Some(Now);

		if self.State == ServiceState::ServiceInfoServiceStateEnum::Running {
			self.Uptime = Now.saturating_sub(self.StateSince);
		}
	}
}

use Hosted::Time::Clock::Clock as _;

use super::*;

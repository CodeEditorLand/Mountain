//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceInfo::UpdateState: replace the lifecycle state and restart the state timer

impl ServiceInfoServiceInfo {
	/// Replace the lifecycle state and restart the state timer.
	pub fn UpdateState(
		&mut self,

		NewState: ServiceState::ServiceInfoServiceStateEnum,
	) {
		self.State = NewState;

		self.StateSince = self.Clock.Uptime();
	}
}

use Hosted::Time::Clock::Clock as _;

use super::*;

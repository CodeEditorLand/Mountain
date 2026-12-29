impl Struct {
	/// Replace the lifecycle state and restart the state timer.
	pub fn UpdateState(&mut self, NewState:ServiceState::Enum) {
		self.State = NewState;

		self.StateSince = self.Clock.Uptime();
	}
}

use Hosted::Time::Clock as _;

use super::*;

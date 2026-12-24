use super::*;

impl Struct {

	/// Record a heartbeat; while `Running`, update `Uptime` from `StateSince`.
	pub fn RecordHeartbeat(&mut self) {
		self.LastHeartbeat = Some(Instant::now());

		if self.State == ServiceState::Enum::Running {
			self.Uptime = self.StateSince.elapsed();
		}
	}
}

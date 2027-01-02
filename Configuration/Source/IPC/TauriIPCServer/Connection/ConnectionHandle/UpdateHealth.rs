//! # LibraryMountain::IPC::TauriIPCServer::Connection::ConnectionHandle::UpdateHealth: updates the score and error count from one operation outcome: +10 points (capped at 100) and a cleared error count on success, -25 points

impl ConnectionConnectionHandle {
	/// Updates the score and error count from one operation outcome: +10 points
	/// (capped at 100) and a cleared error count on success, -25 points
	/// (floored at 0) and one more error on failure; stamps `last_used`.
	pub fn UpdateHealth(&mut self, success: bool) {
		if success {
			self.health_score = (self.health_score + 10.0).min(100.0);

			self.error_count = 0;
		} else {
			self.health_score = (self.health_score - 25.0).max(0.0);

			self.error_count += 1;
		}

		self.last_used = Hosted::Time::Now_Millis::Fn();
	}
}

use super::*;

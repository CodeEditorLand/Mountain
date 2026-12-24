impl Struct {

	/// Increment `FailedMessages` and stamp `LastUpdated`.
	pub fn RecordFailure(&mut self) {
		self.FailedMessages += 1;

		self.LastUpdated = Instant::now();
	}
}

use super::*;

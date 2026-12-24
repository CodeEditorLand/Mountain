use super::*;

impl Struct {

	/// Record one error and stamp `LastUpdated`.
	pub fn RecordError(&mut self) {
		self.ErrorCount += 1;

		self.LastUpdated = Instant::now();
	}
}

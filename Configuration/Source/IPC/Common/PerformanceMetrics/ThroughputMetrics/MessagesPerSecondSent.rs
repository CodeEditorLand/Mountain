impl Struct {

	/// Sent messages per second since `StartTime`, or `0.0` when no time has
	/// elapsed.
	pub fn MessagesPerSecondSent(&self) -> f64 {
		let Elapsed = self.StartTime.elapsed().as_secs_f64();

		if Elapsed > 0.0 { self.MessagesSent as f64 / Elapsed } else { 0.0 }
	}
}

use super::*;

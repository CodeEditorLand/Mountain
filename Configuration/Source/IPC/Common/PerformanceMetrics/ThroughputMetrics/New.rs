use super::*;

impl Struct {

	/// Create zeroed counters with `StartTime` set to now.
	pub fn new() -> Self {
		Self {
			BytesReceived:0,

			BytesSent:0,

			MessagesReceived:0,

			MessagesSent:0,

			StartTime:Instant::now(),
		}
	}
}

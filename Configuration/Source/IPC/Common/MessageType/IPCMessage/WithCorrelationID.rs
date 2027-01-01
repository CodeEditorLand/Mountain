impl MessageTypeIPCMessage {

	/// Attach a correlation id.
	pub fn WithCorrelationID(
		mut self,

		CorrelationID:impl Into<String>,
	) -> Self {
		self.CorrelationID = Some(CorrelationID.into());

		self
	}
}

use super::*;

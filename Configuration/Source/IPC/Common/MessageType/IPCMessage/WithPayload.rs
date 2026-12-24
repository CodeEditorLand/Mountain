use super::*;

impl Struct {

	/// Replace the payload.
	pub fn WithPayload(mut self, Payload:serde_json::Value) -> Self {
		self.Payload = Payload;

		self
	}
}

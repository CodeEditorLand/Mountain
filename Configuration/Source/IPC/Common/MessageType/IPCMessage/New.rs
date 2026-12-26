impl Struct {

	/// Build a message with a fresh UUID, `null` payload, no correlation id
	/// and `Normal` priority.
	pub fn new(Command:impl Into<String>) -> Self {
		Self {
			Command:Command.into(),

			CorrelationID:None,

			ID:uuid::Uuid::new_v4().to_string(),

			Payload:serde_json::Value::Null,

			Priority:MessagePriority::Enum::Normal,

			Timestamp:chrono::Utc::now().timestamp_millis() as u64,
		}
	}
}

use super::*;

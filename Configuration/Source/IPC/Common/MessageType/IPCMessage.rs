//! # Mountain::IPC::Common::MessageType::IPCMessage
//!
//! ## What this is
//!
//! Standard IPC message envelope: `Id`, `Command`, `Payload`, millisecond
//! `Timestamp`, optional `CorrelationId` and `Priority`; built via `new` and
//! the `WithPayload` / `WithCorrelationID` / `WithPriority` builder shims.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

use crate::IPC::Common::MessageType::MessagePriority;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	#[serde(rename = "Id")]
	pub ID:String,

	pub Command:String,

	pub Payload:serde_json::Value,

	pub Timestamp:u64,

	#[serde(rename = "CorrelationId")]
	pub CorrelationID:Option<String>,

	pub Priority:MessagePriority::Enum,
}

impl Struct {
	pub fn new(Command:impl Into<String>) -> Self {
		Self {
			ID:uuid::Uuid::new_v4().to_string(),

			Command:Command.into(),

			Payload:serde_json::Value::Null,

			Timestamp:chrono::Utc::now().timestamp_millis() as u64,

			CorrelationID:None,

			Priority:MessagePriority::Enum::Normal,
		}
	}

	pub fn WithPayload(mut self, Payload:serde_json::Value) -> Self {
		self.Payload = Payload;

		self
	}

	pub fn WithCorrelationID(
		mut self,

		CorrelationID:impl Into<String>,
	) -> Self {
		self.CorrelationID = Some(CorrelationID.into());

		self
	}

	pub fn WithPriority(mut self, Priority:MessagePriority::Enum) -> Self {
		self.Priority = Priority;

		self
	}
}

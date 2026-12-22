//! # LibraryMountain::IPC::Common::MessageType::IPCMessage: message envelope
//!
//! ## Contract
//!
//! - `Struct`: standard IPC message envelope with `ID` (wire name `Id`),
//!   `Command`, `Payload`, millisecond `Timestamp`, optional `CorrelationID`
//!   (wire name `CorrelationId`) and `Priority`.
//! - `new(<Command>) -> Self`: builds a message with a fresh UUID `ID`,
//!   `Payload: null`, `CorrelationID: None`, `Normal` priority and the current
//!   UTC millisecond timestamp.
//! - `WithPayload`, `WithCorrelationID`, `WithPriority`: builder shims that
//!   replace the matching field.
//!
//! ## Limits
//!
//! - `Timestamp` is wall-clock UTC milliseconds truncated to `u64`; no
//!   monotonic guarantee.

use serde::{Deserialize, Serialize};

use crate::IPC::Common::MessageType::MessagePriority;

/// A standard IPC message envelope.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {

	/// Message identifier, serialized as `Id`.
	#[serde(rename = "Id")]
	pub ID:String,

	/// Wire command name.
	pub Command:String,

	/// JSON payload; `null` until set.
	pub Payload:serde_json::Value,

	/// UTC timestamp in milliseconds.
	pub Timestamp:u64,

	/// Optional correlation id, serialized as `CorrelationId`.
	#[serde(rename = "CorrelationId")]
	pub CorrelationID:Option<String>,

	/// Message priority.
	pub Priority:MessagePriority::Enum,
}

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

	/// Replace the payload.
	pub fn WithPayload(mut self, Payload:serde_json::Value) -> Self {
		self.Payload = Payload;

		self
	}

	/// Attach a correlation id.
	pub fn WithCorrelationID(
		mut self,

		CorrelationID:impl Into<String>,
	) -> Self {
		self.CorrelationID = Some(CorrelationID.into());

		self
	}

	/// Set the message priority.
	pub fn WithPriority(mut self, Priority:MessagePriority::Enum) -> Self {
		self.Priority = Priority;

		self
	}
}

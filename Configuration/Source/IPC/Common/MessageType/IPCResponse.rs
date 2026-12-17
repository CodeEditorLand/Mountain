//! # Mountain::IPC::Common::MessageType::IPCResponse
//!
//! ## What this is
//!
//! IPC response envelope: `CorrelationID` (serialised as `CorrelationId`),
//! `Data`, `Success`, optional `Error` and millisecond `Timestamp`; built via
//! `Success`/`Error` constructors that stamp the chrono UTC clock.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	#[serde(rename = "CorrelationId")]
	pub CorrelationID:String,

	pub Data:serde_json::Value,

	pub Success:bool,

	pub Error:Option<String>,

	pub Timestamp:u64,
}

impl Struct {
	pub fn Success(
		CorrelationID:impl Into<String>,

		Data:serde_json::Value,
	) -> Self {
		Self {
			CorrelationID:CorrelationID.into(),

			Data,

			Success:true,

			Error:None,

			Timestamp:chrono::Utc::now().timestamp_millis() as u64,
		}
	}

	pub fn Error(
		CorrelationID:impl Into<String>,

		Error:impl Into<String>,
	) -> Self {
		Self {
			CorrelationID:CorrelationID.into(),

			Data:serde_json::Value::Null,

			Success:false,

			Error:Some(Error.into()),

			Timestamp:chrono::Utc::now().timestamp_millis() as u64,
		}
	}
}

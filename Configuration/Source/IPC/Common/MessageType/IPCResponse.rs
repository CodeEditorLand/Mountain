//! # LibraryMountain::IPC::Common::MessageType::IPCResponse: response envelope
//!
//! ## Contract
//!
//! - `Struct`: IPC response envelope with `CorrelationID` (wire name
//!   `CorrelationId`), `Data`, `Success`, optional `Error` and millisecond
//!   `Timestamp`.
//! - `Success(<CorrelationID>, <Data>) -> Self`: builds a success response with
//!   `Error: None` and the current UTC millisecond timestamp.
//! - `Error(<CorrelationID>, <Error>) -> Self`: builds a failure response with
//!   `Data: null`, `Success: false` and the current UTC millisecond timestamp.
//!
//! ## Limits
//!
//! - Neither constructor validates `CorrelationID`; no matching against a
//!   request happens here.

use serde::{Deserialize, Serialize};

/// An IPC response envelope.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {

	/// Correlation id of the request, serialized as `CorrelationId`.
	#[serde(rename = "CorrelationId")]
	pub CorrelationID:String,

	/// Response payload; `null` on the error form.
	pub Data:serde_json::Value,

	/// Whether the request succeeded.
	pub Success:bool,

	/// Error text; `None` on the success form.
	pub Error:Option<String>,

	/// UTC timestamp in milliseconds.
	pub Timestamp:u64,
}

impl Struct {

	/// Build a success response for `CorrelationID` with `Data`.
	pub fn Success(
		CorrelationID:impl Into<String>,

		Data:serde_json::Value,
	) -> Self {
		Self {
			CorrelationID:CorrelationID.into(),

			Data,

			Error:None,

			Success:true,

			Timestamp:chrono::Utc::now().timestamp_millis() as u64,
		}
	}

	/// Build a failure response for `CorrelationID` with `Error` text.
	pub fn Error(
		CorrelationID:impl Into<String>,

		Error:impl Into<String>,
	) -> Self {
		Self {
			CorrelationID:CorrelationID.into(),

			Data:serde_json::Value::Null,

			Error:Some(Error.into()),

			Success:false,

			Timestamp:chrono::Utc::now().timestamp_millis() as u64,
		}
	}
}

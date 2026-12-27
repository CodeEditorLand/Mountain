//! # LibraryMountain::IPC::Common::MessageType::IPCResponse: response envelope
//!
//! ## Contract
//!
//! - `Struct`: IPC response envelope with `CorrelationID` (wire name
//!   `CorrelationID`; legacy `CorrelationId`/`correlationId`/`correlation_id`
//!   accepted on read), `Data`, `Success`, optional `Error` and millisecond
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

pub mod Success;

pub mod Error;

/// An IPC response envelope.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Correlation id of the request, serialized as `CorrelationID`; legacy
	/// `CorrelationId`/`correlationId`/`correlation_id` are accepted on read.
	#[serde(rename = "CorrelationID", alias = "CorrelationId", alias = "correlationId", alias = "correlation_id")]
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

use serde::{Deserialize, Serialize};

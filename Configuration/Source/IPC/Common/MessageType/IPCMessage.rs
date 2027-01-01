//! # LibraryMountain::IPC::Common::MessageType::IPCMessage: message envelope
//!
//! ## Contract
//!
//! - `MessageTypeIPCMessage`: standard IPC message envelope with `ID` (wire
//!   name `ID`), `Command`, `Payload`, millisecond `Timestamp`, optional
//!   `CorrelationID` (wire name `CorrelationID`; legacy `correlation_id`
//!   accepted on read) and `Priority`.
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

pub mod New;

pub mod WithPayload;

pub mod WithCorrelationID;

pub mod WithPriority;

/// A standard IPC message envelope.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageTypeIPCMessage {
	/// Message identifier, serialized as `ID`.
	#[serde(rename = "ID")]
	pub ID: String,

	/// Wire command name.
	pub Command: String,

	/// JSON payload; `null` until set.
	pub Payload: serde_json::Value,

	/// UTC timestamp in milliseconds.
	pub Timestamp: u64,

	/// Optional correlation id, serialized as `CorrelationID`; legacy
	/// `correlation_id` is accepted on read.
	#[serde(rename = "CorrelationID", alias = "correlation_id")]
	pub CorrelationID: Option<String>,

	/// Message priority.
	pub Priority: MessagePriority::MessageTypeMessagePriorityEnumType,
}

use serde::{Deserialize, Serialize};

use crate::IPC::Common::MessageType::MessagePriority;

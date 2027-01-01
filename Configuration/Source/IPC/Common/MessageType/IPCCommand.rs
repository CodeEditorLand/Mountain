//! # LibraryMountain::IPC::Common::MessageType::IPCCommand: command request envelope
//!
//! ## Contract
//!
//! - `Enum::MessageTypeIPCCommandEnum`: command kind, `Request` (default,
//!   skipped on the wire) or `Cancel { CorrelationID }` targeting the in-flight
//!   request by its existing id.
//! - `MessageTypeIPCCommandRow`: command request envelope with `Command`,
//!   positional `Args`, named `Params`, `Priority` and `Kind`.
//! - `new(<Command>) -> Self`: builds a `Request` with `Normal` priority and
//!   empty `Args` / `Params`.
//! - `WithArg`, `WithParam`, `WithPriority`, `WithCancel`: builder shims;
//!   `WithCancel(<CorrelationID>)` sets `Kind` to `Cancel` without minting a
//!   new id.
//! - `IsRequest(&self) -> bool` and `IsCancel(&self) -> bool`: test `Kind`;
//!   `CorrelationID(&self) -> Option<&str>` returns the id of a `Cancel`.
//!
//! ## Limits
//!
//! - Plain data: no transport, routing or execution; `Kind` is omitted from the
//!   wire when it is `Request`.

pub mod New;

pub mod WithArg;

pub mod WithParam;

pub mod WithPriority;

pub mod WithCancel;

pub mod IsCancel;

/// An IPC command request envelope.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageTypeIPCCommandRow {
	/// Wire command name.
	pub Command: String,

	/// Positional arguments.
	pub Args: Vec<String>,

	/// Named parameters.
	pub Params: BBTreeMap<String, serde_json::Value>,

	/// Request priority.
	pub Priority: MessagePriority::MessageTypeMessagePriorityEnumType,

	/// Cancellation variant. Absent (default `Request`) on the wire for a
	/// normal request; `Cancel { CorrelationID }` targets an in-flight
	/// request by its existing correlation id.
	#[serde(
		default,
		skip_serializing_if = "Enum::MessageTypeIPCCommandEnum::IsRequest"
	)]
	pub Kind: Enum::MessageTypeIPCCommandEnum,
}

pub mod Enum;

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::IPC::Common::MessageType::MessagePriority;

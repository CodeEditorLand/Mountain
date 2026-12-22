//! # LibraryMountain::IPC::Common::MessageType::IPCCommand: command request envelope
//!
//! ## Contract
//!
//! - `Enum`: command kind, `Request` (default, skipped on the wire) or `Cancel
//!   { CorrelationID }` targeting the in-flight request by its existing id.
//! - `Struct`: command request envelope with `Command`, positional `Args`,
//!   named `Params`, `Priority` and `Kind`.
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

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::IPC::Common::MessageType::MessagePriority;

/// Kind of an IPC command envelope.
///
/// `Request` is the pre-existing shape and stays first, so downstream
/// matches keep their ordering and the wire format of a normal request is
/// unchanged (`Kind` is skipped by serde in this form). `Cancel` is the
/// caller-side cancellation variant: it is keyed by the SAME
/// `CorrelationID` the request already carries (copied from
/// `IPCMessage::Struct::CorrelationID`), not by a second identifier scheme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Enum {

	/// A normal request; the default and omitted from the wire.
	Request,

	/// A cancellation of the in-flight request carrying `CorrelationID`.
	Cancel { CorrelationID:String },
}

impl Default for Enum {

	fn default() -> Self { Self::Request }
}

impl Enum {

	/// True only for the implicit normal form; used by serde to keep the
	/// `Kind` key off the wire for normal requests.
	pub fn IsRequest(&self) -> bool { matches!(self, Self::Request) }

	/// The existing correlation id carried by a `Cancel` variant.
	pub fn CorrelationID(&self) -> Option<&str> {
		match self {
			Self::Request => None,

			Self::Cancel { CorrelationID } => Some(CorrelationID.as_str()),
		}
	}
}

/// An IPC command request envelope.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {

	/// Wire command name.
	pub Command:String,

	/// Positional arguments.
	pub Args:Vec<String>,

	/// Named parameters.
	pub Params:HashMap<String, serde_json::Value>,

	/// Request priority.
	pub Priority:MessagePriority::Enum,

	/// Cancellation variant. Absent (default `Request`) on the wire for a
	/// normal request; `Cancel { CorrelationID }` targets an in-flight
	/// request by its existing correlation id.
	#[serde(default, skip_serializing_if = "Enum::IsRequest")]
	pub Kind:Enum,
}

impl Struct {

	/// Build a `Request` command with `Normal` priority and empty arguments.
	pub fn new(Command:impl Into<String>) -> Self {
		Self {
			Args:Vec::new(),

			Command:Command.into(),

			Kind:Enum::Request,

			Params:HashMap::new(),

			Priority:MessagePriority::Enum::Normal,
		}
	}

	/// Append one positional argument.
	pub fn WithArg(mut self, Argument:impl Into<String>) -> Self {
		self.Args.push(Argument.into());

		self
	}

	/// Insert or replace one named parameter.
	pub fn WithParam(
		mut self,

		Key:impl Into<String>,

		Value:serde_json::Value,
	) -> Self {
		self.Params.insert(Key.into(), Value);

		self
	}

	/// Set the command priority.
	pub fn WithPriority(mut self, Priority:MessagePriority::Enum) -> Self {
		self.Priority = Priority;

		self
	}

	/// Mark this command as the cancellation of `CorrelationID`. The id is
	/// the one already assigned to the in-flight request - no new id is
	/// minted. Callers that lack an id simply leave `Kind` as `Request`.
	pub fn WithCancel(mut self, CorrelationID:impl Into<String>) -> Self {
		self.Kind = Enum::Cancel { CorrelationID:CorrelationID.into() };

		self
	}

	/// True when this command is the `Cancel` variant.
	pub fn IsCancel(&self) -> bool { self.Kind.CorrelationID().is_some() }
}

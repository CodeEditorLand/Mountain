//! # LibraryMountain::IPC::Common::MessageType::IPCCommand::Enum: kind of an IPC command envelope

pub mod IsRequest;

pub mod CorrelationID;

pub mod ImplDefault;

/// Kind of an IPC command envelope.
///
/// `Request` is the pre-existing shape and stays first, so downstream
/// matches keep their ordering and the wire format of a normal request is
/// unchanged (`Kind` is skipped by serde in this form). `Cancel` is the
/// caller-side cancellation variant: it is keyed by the SAME
/// `CorrelationID` the request already carries (copied from
/// `IPCMessage::MessageTypeIPCMessage::CorrelationID`), not by a second
/// identifier scheme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageTypeIPCCommandEnum {
	/// A normal request; the default and omitted from the wire.
	Request,

	/// A cancellation of the in-flight request carrying `CorrelationID`.
	Cancel { CorrelationID: String },
}

use serde::{Deserialize, Serialize};

use crate::IPC::Common::MessageType::MessagePriority;

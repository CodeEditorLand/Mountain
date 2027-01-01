//! # LibraryMountain::IPC::Common::MessageType::MessagePriority: priority ladder
//!
//! ## Contract
//!
//! - `MessageTypeMessagePriorityEnumType`: priority ladder `Low = 0`, `Normal =
//!   1` (default), `High = 2`, `Critical = 3`, ordered for `<` / `>`
//!   comparisons.
//! - `Default` yields `Normal`.
//!
//! ## Limits
//!
//! - Serde encodes the variant names, not the discriminants; no queue or
//!   scheduler applies the priority here.

pub mod ImplDefault;

/// Priority carried by an `IPCMessage::MessageTypeIPCMessage` or
/// `IPCCommand::MessageTypeIPCCommandRow`.
#[derive(
	Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum MessageTypeMessagePriorityEnumType {
	/// Lowest priority (`0`).
	Low = 0,

	/// Default priority (`1`).
	Normal = 1,

	/// Elevated priority (`2`).
	High = 2,

	/// Highest priority (`3`).
	Critical = 3,
}

use serde::{Deserialize, Serialize};

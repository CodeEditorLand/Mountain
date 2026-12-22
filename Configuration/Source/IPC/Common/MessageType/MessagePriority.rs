//! # LibraryMountain::IPC::Common::MessageType::MessagePriority: priority ladder
//!
//! ## Contract
//!
//! - `Enum`: priority ladder `Low = 0`, `Normal = 1` (default), `High = 2`,
//!   `Critical = 3`, ordered for `<` / `>` comparisons.
//! - `Default` yields `Normal`.
//!
//! ## Limits
//!
//! - Serde encodes the variant names, not the discriminants; no queue or
//!   scheduler applies the priority here.

use serde::{Deserialize, Serialize};

/// Priority carried by an `IPCMessage::Struct` or `IPCCommand::Struct`.
#[derive(
	Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum Enum {
	/// Lowest priority (`0`).
	Low = 0,

	/// Default priority (`1`).
	Normal = 1,

	/// Elevated priority (`2`).
	High = 2,

	/// Highest priority (`3`).
	Critical = 3,
}

impl Default for Enum {
	fn default() -> Self { Self::Normal }
}

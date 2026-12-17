//! # Mountain::IPC::Common::MessageType::MessagePriority
//!
//! ## What this is
//!
//! Priority ladder used by `IPCMessage::Struct` and `IPCCommand::Struct`:
//! `Low = 0`, `Normal = 1` (default), `High = 2`, `Critical = 3`, ordered for
//! `<`/`>` comparisons.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain serializable enum.

use serde::{Deserialize, Serialize};

#[derive(
	Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum Enum {
	Low = 0,

	Normal = 1,

	High = 2,

	Critical = 3,
}

impl Default for Enum {
	fn default() -> Self { Self::Normal }
}

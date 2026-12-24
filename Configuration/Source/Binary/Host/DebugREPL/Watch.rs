//! # LibraryMountain::Binary::Host::DebugREPL::Watch: record a watcher line
//!
//! ## Contract
//!
//! - `Fn(<Line>)`: appends the line to the watcher ring, dropping the oldest
//!   when the ring is at `Capacity::Const`.
//!
//! ## Limits
//!
//! - In-memory only; poisoned mutex is recovered.

/// Records one watcher line in the bounded ring, dropping the oldest when full.
pub fn Fn(Line:impl Into<String>) {
	let mut Guard = Buffer::Fn().lock().unwrap_or_else(|Each| Each.into_inner());

	if Guard.len() >= Capacity::Const {
		Guard.pop_front();
	}

	Guard.push_back(Line.into());
}

use super::Buffer;
use super::Capacity;

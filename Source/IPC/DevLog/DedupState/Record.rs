//! # DevLog::DedupState::Record: one suppression slot
//!
//! ## What this is
//!
//! The last logged key and how many times it has repeated, so `dev_log!` can
//! emit a `(xN)` tail when the key finally changes.
//!
//! ## What it refuses
//!
//! - An unbounded history: only the most recent key is held, because the
//!   suppression is consecutive, not global.

pub struct Struct {
	pub LastKey:String,

	pub Count:u64,
}

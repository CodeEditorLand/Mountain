//! # IPC::DevLog::DedupState: consecutive-duplicate suppression
//!
//! ## What this is
//!
//! The buffer `dev_log!` uses under `Trace=short`: the last logged key plus a
//! repeat count, flushed as a `(xN)` tail when the key changes.
//!
//! ## What it refuses
//!
//! - A lost repeat: the counter is only reset by a key change, so a run of
//!   identical lines always collapses to one line plus its count.
//!
//! Implementation detail: `Const` is the one slot the macro locks; it is read
//! by `dev_log!` alone.

use std::sync::Mutex;

pub mod Record {

	//! # DevLog::DedupState::Record: one suppression slot
	//!
	//! ## What this is
	//!
	//! The last logged key and how many times it has repeated, so `dev_log!`
	//! can emit a `(xN)` tail when the key finally changes.
	//!
	//! ## What it refuses
	//!
	//! - An unbounded history: only the most recent key is held, because the
	//!   suppression is consecutive, not global.

	pub struct Struct {
		pub LastKey:String,

		pub Count:u64,
	}
}

pub static Const:Mutex<Record::Struct> =
	Mutex::new(Record::Struct { LastKey:String::new(), Count:0 });

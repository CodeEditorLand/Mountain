//! # LibraryMountain::IPC::NotificationProgress::Event: typed events emitted by the notification/progress actor
//!
//! ## Contract
//!
//! - `Emit` asks the sink to emit one renderer event on `Channel` with
//!   `Payload`, preserving the exact wire shape of the legacy handlers.
//! - `ArmFlush` asks the sink to schedule one timer that sends
//!   `Command::FlushDue { ID, Generation, Now }` after `After`; the actor arms
//!   at most one timer per active item until the flush is handled.
//! - `Shutdown` is observational and asks for no renderer work.
//!
//! ## Limits
//!
//! - Events are transport-agnostic: the actor itself never touches Tauri.

/// Reason class of one emitted renderer event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmitKind {
	/// `sky://notification/progress-begin`.
	Begin,

	/// `sky://notification/progress-update` (coalesced pending update).
	Update,

	/// `sky://notification/progress-end` from an explicit `End`.
	End,

	/// `sky://notification/progress-end` synthesized by lazy expiry.
	Expired,

	/// `sky://notification/progress-end` synthesized when the oldest active
	/// item is evicted to stay within `Configuration::MaxActive`.
	Evicted,

	/// `sky://notification/progress-end` synthesized by `Cancel`.
	Cancelled,
}

/// Typed events emitted by `NotificationProgressActor`.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
	/// Emit `Payload` on the static renderer `Channel`.
	Emit { Channel: &'static str, Payload: Value, Kind: EmitKind },

	/// Schedule one flush timer for `ID` at `Generation` after `After`.
	ArmFlush { ID: String, Generation: u64, After: Duration },

	/// The actor cleared all active items and closed.
	Shutdown { Active: usize, Pending: usize },
}

use std::time::Duration;

use serde_json::Value;

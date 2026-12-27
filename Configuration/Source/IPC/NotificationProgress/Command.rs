//! # LibraryMountain::IPC::NotificationProgress::Command: typed commands for the notification/progress actor
//!
//! ## Contract
//!
//! - `Begin`, `Update`, `End` and `Cancel` carry the monotonic millisecond
//!   `Now` tick so expiry is deterministic and no wall-clock read happens
//!   inside the actor handler.
//! - `FlushDue` is the timer completion carrying the `Id` and `Generation` it
//!   was armed for; a stale generation is ignored and counted.
//! - `Shutdown` clears all active state and closes the actor to writes.
//!
//! ## Limits
//!
//! - Write commands carry a `oneshot::Sender` reply; the actor never skips the
//!   state transition when the receiver is gone.

use tokio::sync::oneshot;

use super::Outcome::{
	BeginOutcome,
	CancelOutcome,
	EndOutcome,
	ShutdownOutcome,
	UpdateOutcome,
};

/// Typed commands accepted by `NotificationProgressActor`.
pub enum Command {
	/// Start one notification progress item.
	Begin {
		Id:String,
		Title:String,
		Cancellable:bool,
		Now:u64,
		Reply:oneshot::Sender<BeginOutcome>,
	},

	/// Report progress for one notification progress item.
	Update {
		Id:String,
		Message:String,
		Increment:f64,
		Now:u64,
		Reply:oneshot::Sender<UpdateOutcome>,
	},

	/// End one notification progress item, flushing any pending update first.
	End { Id:String, Now:u64, Reply:oneshot::Sender<EndOutcome> },

	/// Cancel one notification progress item (settles Mountain's state; the
	/// extension-host cancel notification remains Sky's responsibility).
	Cancel { Id:String, Now:u64, Reply:oneshot::Sender<CancelOutcome> },

	/// Timer completion for the coalescing window armed for `Id` at
	/// `Generation`.
	FlushDue { Id:String, Generation:u64, Now:u64 },

	/// Clear all active state and close the actor to writes.
	Shutdown { Reply:oneshot::Sender<ShutdownOutcome> },
}

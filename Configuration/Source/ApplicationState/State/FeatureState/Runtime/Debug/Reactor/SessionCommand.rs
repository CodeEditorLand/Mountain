//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::SessionCommand: SessionCommand

/// Typed commands accepted by the debug session/breakpoint reactor.
pub enum SessionCommand {
	/// Stores `entry` under its session id, focuses that session and clears
	/// the focused stack item.
	RegisterSession {
		/// Session entry to insert, replacing any entry with the same id.
		entry: DebugSessionEntry,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes `session_id` and replies with the removed entry, or `None`
	/// when the session was absent.
	UnregisterSession {
		/// Session id to remove.
		session_id: String,

		/// Carries the removed entry back to the caller.
		reply: oneshot::Sender<Option<DebugSessionEntry>>,
	},

	/// Records the ext-host debug adapter handle for `session_id`.
	RegisterAdapterHandle {
		/// Session id that owns the handle.
		session_id: String,

		/// Numeric ext-host adapter handle.
		handle: u32,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes and returns the adapter handle for `session_id`.
	UnregisterAdapterHandle {
		/// Session id whose handle should be removed.
		session_id: String,

		/// Carries the removed handle back to the caller.
		reply: oneshot::Sender<Option<u32>>,
	},

	/// Inserts or replaces each breakpoint by id.
	AddBreakpoints {
		/// Breakpoint entries to insert in order.
		entries: Vec<BreakpointEntry>,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes breakpoints by id; absent ids are skipped.
	RemoveBreakpoints {
		/// Breakpoint ids to remove.
		ids: Vec<String>,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Replaces the focused session id.
	SetActiveSession {
		/// Session id to focus, or `None` to clear the pointer.
		session_id: Option<String>,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Clears the focused session when it matches `session_id` and replies
	/// with the remaining focused session id.
	ClearActiveSession {
		/// Session id expected to be focused.
		session_id: String,

		/// Carries the remaining focused session id back to the caller.
		reply: oneshot::Sender<Option<String>>,
	},

	/// Replaces the focused stack item.
	SetActiveStackItem {
		/// Stack item DTO to focus, or `None` to clear it.
		item: Option<Value>,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Appends one line to a session's debug console and replies with the
	/// updated `{ sessionId, lines }` snapshot.
	AppendConsole {
		/// Session id whose console buffer grows.
		session_id: String,

		/// Console line category (`console`, `stderr`, ...).
		category: String,

		/// Console line text.
		output: String,

		/// Carries the updated console snapshot back to the caller.
		reply: oneshot::Sender<Value>,
	},
}

use serde_json::Value;
use tokio::sync::oneshot;

use crate::ApplicationState::State::FeatureState::Runtime::Debug::{
	BreakpointEntry::DebugBreakpointEntryRowType as BreakpointEntry,
	DebugSessionEntry::DebugDebugSessionEntry as DebugSessionEntry,
};

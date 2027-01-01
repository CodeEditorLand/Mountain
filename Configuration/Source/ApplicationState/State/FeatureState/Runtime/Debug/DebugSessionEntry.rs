//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry: active debug session row
//!
//! ## Contract
//!
//! - `Struct = Container<DebugSessionEntryKind>` (`Row<...>`): one canonical
//!   active debug session row whose `Body` (`SessionEntryFields`) carries
//!   `SessionID`, `DebugType`, `SideCarIdentifier`, the typed `StdinSender`
//!   session-channel handle and `ChildPID`.
//! - `SessionChannel` is the typed session stdin-channel payload: it wraps the
//!   optional `tokio::sync::mpsc::UnboundedSender<Vec<u8>>` (not
//!   `PartialEq`/`Eq` in tokio) with identity equality (`same_channel`) and a
//!   bounded debug rendering, so dropping the row still drops the sender and
//!   signals adapter shutdown; no parallel channel table exists.
//! - `New(SessionID, DebugType, SideCarIdentifier, StdinSender, ChildPID)`
//!   builds one row with canonical identity `DebugSessionEntry:<SessionID>`.

/// Typed session stdin-channel payload of one debug session row.
#[derive(Clone, Default)]
pub struct SessionChannel(
	pub Option<tokio::sync::mpsc::UnboundedSender<Vec<u8>>>,
);

impl SessionChannel {
	/// Wraps an optional adapter stdin sender.
	pub fn From_Option(
		Sender: Option<tokio::sync::mpsc::UnboundedSender<Vec<u8>>>,
	) -> Self {
		Self(Sender)
	}

	/// Whether the session has a live adapter stdin sender (executable adapter
	/// kind).
	pub fn Is_Open(&self) -> bool { self.0.is_some() }

	/// The adapter stdin sender handle, when present.
	pub fn Sender(
		&self,
	) -> Option<tokio::sync::mpsc::UnboundedSender<Vec<u8>>> {
		self.0.clone()
	}
}

impl std::fmt::Debug for SessionChannel {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(match self.0.is_some() {
			true => "SessionChannel(open)",

			false => "SessionChannel(closed)",
		})
	}
}

impl PartialEq for SessionChannel {
	fn eq(&self, Other: &Self) -> bool {
		match (&self.0, &Other.0) {
			(None, None) => true,

			(Some(Left), Some(Right)) => Left.same_channel(Right),

			_ => false,
		}
	}
}

impl Eq for SessionChannel {}

/// Typed body of one active debug session row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionEntryFields {
	/// Session ID assigned at `StartDebugging` time.
	pub SessionID: String,

	/// Debug type (e.g. `node`, `chrome`) - mirrors the configuration
	/// `type` field, used for diagnostics and routing.
	pub DebugType: String,

	/// Sidecar that owns the configuration-provider / adapter-descriptor
	/// factory. Used for reverse-RPC dispatch when the adapter is not a
	/// spawned executable.
	pub SideCarIdentifier: String,

	/// Channel that writes raw DAP frame bytes to the adapter's stdin.
	/// Closed for non-executable adapter kinds.
	pub StdinSender: SessionChannel,

	/// PID of the spawned adapter process (when applicable). `None` for
	/// non-executable kinds. Mountain doesn't keep a live `Child` handle
	/// here because `Child` isn't `Clone`; the process termination is
	/// signalled via dropping `StdinSender`, which the spawn's
	/// stdout/stderr drain tasks treat as shutdown.
	pub ChildPID: Option<u32>,
}

/// Canonical Container subject kind for one active debug session row.
Common::Define_Notice_Kind!(
	DebugSessionEntryKind,
	"DebugSessionEntry",
	SessionEntryFields
);

/// Active debug session entry: canonical `Container<DebugSessionEntryKind>`
/// row.
pub type DebugDebugSessionEntry = Common::Notice::Row<DebugSessionEntryKind>;

/// Builds one active debug session row with canonical identity
/// `DebugSessionEntry:<SessionID>`.
pub fn New(
	SessionID: String,

	DebugType: String,

	SideCarIdentifier: String,

	StdinSender: Option<tokio::sync::mpsc::UnboundedSender<Vec<u8>>>,

	ChildPID: Option<u32>,
) -> DebugDebugSessionEntry {
	DebugDebugSessionEntry::From_Body(
		format!("DebugSessionEntry:{SessionID}"),
		SessionEntryFields {
			SessionID,
			DebugType,
			SideCarIdentifier,
			StdinSender: SessionChannel::From_Option(StdinSender),
			ChildPID,
		},
	)
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;

use crate::dev_log;

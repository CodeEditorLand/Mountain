//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::SessionSnapshot: SessionSnapshot

use serde_json::Value;
use bbtree::unsync::BBTreeMap;

use crate::ApplicationState::State::FeatureState::Runtime::Debug::{
	BreakpointEntry::DebugBreakpointEntryRowType as BreakpointEntry,
	DebugSessionEntry::DebugDebugSessionEntry as DebugSessionEntry,
};

/// Immutable snapshot of the debug session, breakpoint and console state.
///
/// Published by `SessionReactor` after every applied command. Readers borrow
/// it synchronously through `SessionHandle::Read` / `SessionHandle::Snapshot`.
#[derive(Clone)]
pub struct SessionSnapshot {
	/// Active debug sessions indexed by session id.
	pub DebugSessions: BBTreeMap<String, DebugSessionEntry>,

	/// Numeric ext-host debug adapter handles keyed by session id.
	pub DebugAdapterHandles: BBTreeMap<String, u32>,

	/// Breakpoints keyed by breakpoint id, in key order.
	pub Breakpoints: BBTreeMap<String, BreakpointEntry>,

	/// Focused debug session id, or `None` when no session is focused.
	pub ActiveDebugSessionID: Option<String>,

	/// Focused stack item (`stackFrame` or `thread` DTO), or `None`.
	pub ActiveStackItem: Option<Value>,

	/// Per-session debug console snapshots keyed by session id.
	pub DebugConsoles: BBTreeMap<String, Value>,
}

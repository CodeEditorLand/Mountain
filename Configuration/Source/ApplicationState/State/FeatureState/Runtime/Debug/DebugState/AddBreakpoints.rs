//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::AddBreakpoints: AddBreakpoints

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Inserts or replaces breakpoints from a `debug:addBreakpoints` call.
	/// The stored `raw` field is returned by `GetBreakpoints` for
	/// round-tripping the payload shape VS Code expects.
	pub fn AddBreakpoints(&self, Entries:Vec<BreakpointEntry>) {
		for Entry in Entries {
			let _ = self.Breakpoints.insert(Entry.id.clone(), Entry);
		}
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Inserts or replaces breakpoints from a `debug:addBreakpoints` call.
	/// The stored `raw` field is returned by `GetBreakpoints` for
	/// round-tripping the payload shape VS Code expects.
	pub async fn AddBreakpoints(&self, Entries:Vec<BreakpointEntry>) {
		self.Sessions.AddBreakpoints(Entries).await;
	}
}

use std::sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::{
		BreakpointEntry::DebugBreakpointEntryRowType as BreakpointEntry,
		DebugState::DebugDebugStateRow,
	},
	dev_log,
};

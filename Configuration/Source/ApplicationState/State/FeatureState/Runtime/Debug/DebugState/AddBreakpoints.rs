//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::AddBreakpoints: AddBreakpoints

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::BreakpointEntry::Struct as BreakpointEntry;

impl Struct {
	/// Inserts or replaces breakpoints from a `debug:addBreakpoints` call.
	/// The stored `raw` field is returned by `GetBreakpoints` for
	/// round-tripping the payload shape VS Code expects.
	pub fn AddBreakpoints(&self, Entries:Vec<BreakpointEntry>) {
		for Entry in Entries {
			let _ = self.Breakpoints.insert(Entry.id.clone(), Entry);
		}
	}
}

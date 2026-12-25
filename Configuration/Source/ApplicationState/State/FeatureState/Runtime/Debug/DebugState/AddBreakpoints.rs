//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::AddBreakpoints: AddBreakpoints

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

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use bbtree::BBTreeMap;
use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::{
		BreakpointEntry::Struct as BreakpointEntry,
		DebugState::Struct,
	},
	dev_log,
};

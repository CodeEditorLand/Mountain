//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetBreakpoints: GetBreakpoints

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Returns the raw JSON values for all stored breakpoints, suitable for
	/// returning directly from `debug:getBreakpoints`.
	pub fn GetBreakpoints(&self) -> Vec<serde_json::Value> {
		let mut Raw = Vec::new();

		let _ = self.Breakpoints.scan::<String, ()>(.., |_, Entry| {
			Raw.push(Entry.raw.clone());

			std::ops::ControlFlow::Continue(())
		});

		Raw
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Returns the raw JSON values for all stored breakpoints, suitable for
	/// returning directly from `debug:getBreakpoints`.
	pub fn GetBreakpoints(&self) -> Vec<serde_json::Value> {
		self.Sessions.Read(|Snapshot| {
			Snapshot
				.Breakpoints
				.values()
				.map(|Entry| Entry.raw.clone())
				.collect()
		})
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
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct,
	dev_log,
};

//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetBreakpoints: GetBreakpoints

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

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
impl DebugDebugStateRow {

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

use std::sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::DebugDebugStateRow,
	dev_log,
};

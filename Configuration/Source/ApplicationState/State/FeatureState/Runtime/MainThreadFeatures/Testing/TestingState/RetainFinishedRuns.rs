//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::RetainFinishedRuns: RetainFinishedRuns

impl Struct {
	/// Prunes the oldest finished test runs so at most `MaxFinishedRuns`
	/// remain, removing each pruned run's outputs, coverage and messages too.
	///
	/// A run is finished when it carries `finishedAt` or a terminal `status`
	/// (`passed`, `failed`, `skipped` or `errored`). Active runs are never
	/// touched.
	pub fn RetainFinishedRuns(&self) {
		let mut Finished:Vec<(u64, String)> = self
			.Runs
			.Keys()
			.into_iter()
			.filter_map(|Key| {
				let Run = self.Runs.Get(&Key)?;

				let Status =
					Run.get("status").and_then(Value::as_str).unwrap_or("");

				let Done = Run.get("finishedAt").is_some()
					|| matches!(
						Status,
						"passed" | "failed" | "skipped" | "errored"
					);

				if !Done {
					return None;
				}

				let Order = Key
					.strip_prefix("test-run-")
					.and_then(|Text| Text.parse::<u64>().ok())
					.unwrap_or(0);

				Some((Order, Key))
			})
			.collect();

		if Finished.len() <= MaxFinishedRuns {
			return;
		}

		Finished.sort_by_key(|(Order, _)| *Order);

		let Remove = Finished.len() - MaxFinishedRuns;

		for (_, Key) in Finished.into_iter().take(Remove) {
			self.Runs.Remove(&Key);

			self.Outputs.Remove(&Key);

			self.Coverage.Remove(&Key);

			self.Messages.Remove(&Key);
		}
	}
}

use std::collections::BTreeMap;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use parking_lot::Mutex;
use serde_json::Value;
use serde_json::json;
use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::Struct;
use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::MaxFinishedRuns::Const as MaxFinishedRuns;

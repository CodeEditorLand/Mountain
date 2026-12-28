//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::RetainFinishedRuns: RetainFinishedRuns

impl Struct {

	/// Prunes the oldest finished test runs so at most `MaxFinishedRuns`
	/// remain, removing each pruned run's outputs, coverage and messages too.
	///
	/// A run is finished when it carries `finishedAt` or a terminal `status`
	/// (`passed`, `failed`, `skipped` or `errored`). Active runs are never
	/// touched.
	#[cfg(not(feature = "ReactorMainThread"))]
	pub fn RetainFinishedRuns(&self) {
		let mut Finished:Vec<(u64, String)> = self
			.Runs
			.Keys()
			.into_iter()
			.filter_map(|Key| {
				let Run = self.Runs.Get(&Key)?;

				if !(Run.get("finishedAt").is_some()
					|| matches!(
						Run.get("status").and_then(Value::as_str).unwrap_or(""),

						"passed" | "failed" | "skipped" | "errored"
					)) {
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

	/// `ReactorMainThread` mode: the same retention policy, awaiting each
	/// typed removal command so the pruned runs and their outputs, coverage
	/// and messages are gone from the published snapshots on return.
	#[cfg(feature = "ReactorMainThread")]
	pub async fn RetainFinishedRuns(&self) {
		let mut Finished:Vec<(u64, String)> = self
			.Runs
			.Keys()
			.into_iter()
			.filter_map(|Key| {
				let Run = self.Runs.Get(&Key)?;

				if !(Run.get("finishedAt").is_some()
					|| matches!(
						Run.get("status").and_then(Value::as_str).unwrap_or(""),

						"passed" | "failed" | "skipped" | "errored"
					)) {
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
			self.Runs.Remove(&Key).await;

			self.Outputs.Remove(&Key).await;

			self.Coverage.Remove(&Key).await;

			self.Messages.Remove(&Key).await;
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

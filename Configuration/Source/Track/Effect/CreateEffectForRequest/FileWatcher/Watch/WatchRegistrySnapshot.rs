//! # CreateEffectForRequest::FileWatcher::Watch::WatchRegistrySnapshot: watcher registry snapshot reader

/// Reads the live watcher registry into primary and alias handle lists.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) fn Fn(
	run_time: &crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime,
) -> (Vec<String>, Vec<(String, String)>) {
	let State = WatcherState::Get(run_time.Environment.as_ref());

	let Primaries: Vec<String> = State
		.Entries
		.lock()
		.ok()
		.map(|Guard| Guard.iter().map(|(Handle, _)| Handle.clone()).collect())
		.unwrap_or_default();

	(Primaries, {
		let Eliminated: Vec<(String, String)> = State
			.HandleToPrimary
			.lock()
			.ok()
			.map(|Guard| {
				Guard
					.iter()
					.map(|(Handle, Primary)| (Handle.clone(), Primary.clone()))
					.collect()
			})
			.unwrap_or_default();

		Eliminated
	})
}

use crate::Environment::Workspace::FileWatcherProvider::State::Watchers::WatcherState::WatchersWatcherState as WatcherState;

//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::SettingsSearch::Cancellation::SettingsSearchSignal: cancellation watch receiver

/// Returns a fresh cancel receiver for `SearchID`, creating the search's watch
/// sender when the fan-out starts.
pub(in super::super::super) fn Fn(SearchID:&str) -> watch::Receiver<bool> {

	let Ok(mut State) = super::SettingsSearchStates::Fn().lock() else {
		let (_, Receiver) = watch::channel(false);

		return Receiver;
	};

	let Cancelled = State.Cancelled.contains(SearchID);

	let Sender =
		State.Signals.entry(SearchID.to_string()).or_insert_with(|| {
			let (Sender, _) = watch::channel(Cancelled);

			Arc::new(Sender)
		});

	Sender.subscribe()
}

use std::sync::Arc;

use tokio::sync::watch;

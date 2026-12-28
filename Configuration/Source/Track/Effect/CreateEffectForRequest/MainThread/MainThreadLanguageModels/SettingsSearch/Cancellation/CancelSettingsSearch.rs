//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::SettingsSearch::Cancellation::CancelSettingsSearch: cancellation marker and wake

/// Records that the settings search named `SearchID` was cancelled and wakes
/// the watch signal of an in-flight fan-out, if one exists.
pub(in super::super::super) fn Fn(SearchID:&str) {

	if SearchID.is_empty() {
		return;
	}

	if let Ok(mut State) = super::SettingsSearchStates::Fn().lock() {
		State.Cancelled.insert(SearchID.to_string());

		if let Some(Sender) = State.Signals.get(SearchID) {
			let _ = Sender.send(true);
		}
	}
}

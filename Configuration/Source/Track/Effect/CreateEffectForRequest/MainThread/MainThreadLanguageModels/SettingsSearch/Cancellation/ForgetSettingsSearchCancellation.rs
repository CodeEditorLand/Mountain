//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::SettingsSearch::Cancellation::ForgetSettingsSearchCancellation: cancellation marker cleanup

/// Drops the cancellation marker once the fan-out for `SearchID` finished.
pub(in super::super::super) fn Fn(SearchID: &str) {
	if SearchID.is_empty() {
		return;
	}

	if let Ok(mut State) = super::SettingsSearchStates::Fn().lock() {
		State.Cancelled.remove(SearchID);

		State.Signals.remove(SearchID);
	}
}

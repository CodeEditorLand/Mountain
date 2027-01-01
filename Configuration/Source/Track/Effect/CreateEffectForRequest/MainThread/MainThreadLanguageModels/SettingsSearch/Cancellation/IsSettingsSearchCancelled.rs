//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::SettingsSearch::Cancellation::IsSettingsSearchCancelled: cancellation predicate

/// Returns whether the settings search named `SearchID` was cancelled.
pub(in super::super::super) fn Fn(SearchID:&str) -> bool {

	if SearchID.is_empty() {
		return false;
	}

	super::SettingsSearchStates::Fn()
		.lock()
		.map(|State| State.Cancelled.contains(SearchID))
		.unwrap_or(false)
}

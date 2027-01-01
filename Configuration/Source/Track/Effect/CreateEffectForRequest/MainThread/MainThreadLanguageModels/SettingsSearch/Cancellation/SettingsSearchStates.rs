//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::SettingsSearch::Cancellation::SettingsSearchStates: cancellation state accessor

/// Returns the process-wide AI settings-search cancellation state.
pub(in super::super::super) fn Fn()
-> &'static Mutex<super::SettingsSearchState::CancellationSettingsSearchState> {
	super::CancelledSettingsSearches::Static.get_or_init(|| {
		Mutex::new(
			super::SettingsSearchState::CancellationSettingsSearchState {
				Cancelled: BBTreeSet::new(),

				Signals: BBTreeMap::new(),
			},
		)
	})
}

use std::sync::Mutex;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

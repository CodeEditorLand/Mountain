//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::SettingsSearch::Cancellation::SettingsSearchStates: cancellation state accessor

use std::{
	collections::{HashMap, HashSet},
	sync::Mutex,
};

/// Returns the process-wide AI settings-search cancellation state.
pub(in super::super::super) fn Fn() -> &'static Mutex<super::SettingsSearchState::Struct> {
	super::CancelledSettingsSearches::Static.get_or_init(|| {
		Mutex::new(super::SettingsSearchState::Struct {
			Cancelled:HashSet::new(),

			Signals:HashMap::new(),
		})
	})
}

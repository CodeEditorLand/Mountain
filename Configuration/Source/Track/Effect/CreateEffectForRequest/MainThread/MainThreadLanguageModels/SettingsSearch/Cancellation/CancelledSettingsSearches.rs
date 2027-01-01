//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::SettingsSearch::Cancellation::CancelledSettingsSearches: process-wide cancellation state

pub(in super::super::super) static Static:OnceLock<
	Mutex<super::SettingsSearchState::CancellationSettingsSearchState>,

> = OnceLock::new();

use std::sync::{Mutex, OnceLock};

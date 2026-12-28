//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::SettingsSearch::Cancellation::SettingsSearchState: cancellation state struct

/// Process-wide AI settings-search cancellation state: the ids Sky cancelled
/// (which may arrive before the start effect) plus one watch sender per search
/// currently fanning out, so a cancel dispatch can abort the in-flight
/// `$startSearch` request.
pub(in super::super::super) struct Struct {

	pub(in super::super::super) Cancelled:HashSet<String>,

	pub(in super::super::super) Signals:
		HashMap<String, Arc<watch::Sender<bool>>>,
}

use std::{
	collections::{HashMap, HashSet},
	sync::Arc,
};

use tokio::sync::watch;

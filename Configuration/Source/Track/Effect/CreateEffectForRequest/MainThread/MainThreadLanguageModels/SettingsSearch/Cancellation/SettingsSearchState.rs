//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::SettingsSearch::Cancellation::SettingsSearchState: cancellation state struct

/// Process-wide AI settings-search cancellation state: the ids Sky cancelled
/// (which may arrive before the start effect) plus one watch sender per search
/// currently fanning out, so a cancel dispatch can abort the in-flight
/// `$startSearch` request.
pub(in super::super::super) struct CancellationSettingsSearchState {

	pub(in super::super::super) Cancelled:BBTreeSet<String>,

	pub(in super::super::super) Signals:
		BBTreeMap<String, Arc<watch::Sender<bool>>>,
}

use std::sync::Arc;

use tokio::sync::watch;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

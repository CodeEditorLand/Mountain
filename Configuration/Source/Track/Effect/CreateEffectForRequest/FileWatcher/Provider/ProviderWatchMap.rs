//! # CreateEffectForRequest::FileWatcher::Provider::ProviderWatchMap: provider watch table accessor

/// Returns the session-keyed provider watch table.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) fn Fn()

-> &'static Mutex<bbtree::unsync::BBTreeMap<String, ProviderWatch>> {

	ProviderWatches.get_or_init(|| Mutex::new(bbtree::unsync::BBTreeMap::new()))
}

use std::sync::Mutex;

use super::{
	ProviderWatch::ProviderProviderWatch as ProviderWatch,
	ProviderWatches::Static as ProviderWatches,
};

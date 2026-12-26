//! # CreateEffectForRequest::FileWatcher::Provider::ProviderWatchMap: provider watch table accessor

/// Returns the session-keyed provider watch table.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) fn Fn()

-> &'static Mutex<std::collections::HashMap<String, ProviderWatch>> {

	ProviderWatches.get_or_init(|| Mutex::new(std::collections::HashMap::new()))
}

use std::sync::Mutex;

use super::{
	ProviderWatch::Struct as ProviderWatch,
	ProviderWatches::Static as ProviderWatches,
};

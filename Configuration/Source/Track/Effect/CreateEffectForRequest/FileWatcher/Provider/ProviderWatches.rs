//! # CreateEffectForRequest::FileWatcher::Provider::ProviderWatches: provider watch table

/// Ext-host session -> provider watch entry, keyed by the `f64` bit pattern so
/// distinct random sessions never collide textually.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) static Static:OnceLock<
	Mutex<bbtree::unsync::BBTreeMap<String, ProviderWatch>>,

> = OnceLock::new();

use std::sync::{Mutex, OnceLock};

use super::ProviderWatch::ProviderProviderWatch as ProviderWatch;

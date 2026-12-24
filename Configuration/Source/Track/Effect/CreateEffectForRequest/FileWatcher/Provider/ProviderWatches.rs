//! # CreateEffectForRequest::FileWatcher::Provider::ProviderWatches: provider watch table

use std::sync::{Mutex, OnceLock};

use super::ProviderWatch::Struct as ProviderWatch;

/// Ext-host session -> provider watch entry, keyed by the `f64` bit pattern so
/// distinct random sessions never collide textually.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) static Static:OnceLock<
	Mutex<std::collections::HashMap<String, ProviderWatch>>,
> = OnceLock::new();

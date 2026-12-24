//! # CreateEffectForRequest::FileWatcher::Provider::NextProviderWatchSession: provider session counter

use std::sync::atomic::AtomicU64;

/// Monotonic numeric session handed to `Bridge::Watch::Watch::Fn`. The ext-host session
/// is a random `f64`, so this counter is the stable `u64` mapping the bridge
/// needs; the ext-host session itself is kept for `$onFileEvent`.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) static Static:AtomicU64 = AtomicU64::new(1);

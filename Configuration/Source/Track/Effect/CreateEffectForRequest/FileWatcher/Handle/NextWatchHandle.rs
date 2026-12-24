//! # CreateEffectForRequest::FileWatcher::Handle::NextWatchHandle: watch handle counter

/// Monotonic handle counter for `FileWatcher.Watch` registrations. Prefixed
/// with `watch-` so a generated handle never collides with Wind's numeric
/// `file:watch` handles in the shared provider registry.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) static Static:AtomicU64 = AtomicU64::new(1);

use std::sync::atomic::AtomicU64;

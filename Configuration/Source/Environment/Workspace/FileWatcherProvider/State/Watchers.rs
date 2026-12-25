//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Watchers: category router
//!
//! Watcher registry state: the shared `WatcherState`, per-handle entries,
//! handle liveness and the registration dedup key.

pub mod DedupKey;

pub mod WatcherEntry;

pub mod WatcherHandleKnown;

pub mod WatcherState;

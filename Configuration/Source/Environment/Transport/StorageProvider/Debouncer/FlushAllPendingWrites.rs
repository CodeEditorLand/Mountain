//! # LibraryMountain::Environment::Transport::StorageProvider::Debouncer::FlushAllPendingWrites: flush every queued snapshot

/// Flushes every pending snapshot in the shared `Hosted::Persistence` stores
/// immediately. Called from the shutdown save path before the final memento
/// write so a workspace debounce window cannot be lost on exit.
pub async fn Fn() { MementoStore::Flush_All(); }

use crate::ApplicationState::Internal::Persistence::MementoStore;

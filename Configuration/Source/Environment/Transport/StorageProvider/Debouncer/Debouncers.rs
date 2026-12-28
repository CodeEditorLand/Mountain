//! # LibraryMountain::Environment::Transport::StorageProvider::Debouncer::Debouncers: flush adapters
//!
//! Router for the flush adapters over `Hosted::Persistence`; each child owns
//! one operation.

#[path = "FlushAllPendingWrites.rs"]
pub mod FlushAllPendingWrites;

#[path = "FlushPendingWrites.rs"]
pub mod FlushPendingWrites;

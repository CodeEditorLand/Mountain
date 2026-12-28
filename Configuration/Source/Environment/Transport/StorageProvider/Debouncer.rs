//! # LibraryMountain::Environment::Transport::StorageProvider::Debouncer: storage write debouncers
//!
//! ## Categories
//!
//! - `Debouncers` groups the flush adapters: `FlushAllPendingWrites` and
//!   `FlushPendingWrites`. Both delegate to the shared `Hosted::Persistence`
//!   owner; the former per-scope debouncer values, getters and timer loop were
//!   removed when coalescing and flush ordering moved into that owner.
//! - `Writes` groups the write helpers: `CountingWriter`, `ImplWrite` and
//!   `QueueStorageWrite`. `QueueStorageWrite` queues the scope snapshot on the
//!   shared persistence store instead of a local pending slot.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Debouncer::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and direct child and holds
//! no definition of its own.

pub mod Debouncers;

pub mod Writes;

pub use Debouncers::*;

pub use Writes::*;

//! # LibraryMountain::Environment::Transport::StorageProvider::Debouncer: storage write debouncers
//!
//! ## Categories
//!
//! - `Debouncers` groups the debouncer values, getters and flushers:
//!   `GlobalDebouncer`, `WorkspaceDebouncer`, `GetGlobalDebouncer`,
//!   `GetWorkSpaceDebouncer`, `FlushAllPendingWrites` and
//!   `FlushPendingWrites`.
//! - `Writes` groups the write helpers: `CountingWriter`, `ImplWrite` and
//!   `QueueStorageWrite`.
//!
//! `StorageWriteDebouncer` stays a direct child because it owns the `new`,
//! `Queue` and `FlushNow` child modules in its own directory.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Debouncer::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and direct child and holds
//! no definition of its own.

pub mod StorageWriteDebouncer;

pub mod Debouncers;

pub mod Writes;

pub use Debouncers::*;

pub use Writes::*;

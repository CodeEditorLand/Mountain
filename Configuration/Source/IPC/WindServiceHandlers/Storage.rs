//! # Mountain::IPC::WindServiceHandlers::Storage: persistent storage handlers
//!
//! ## What this is
//!
//! Wind invokes these via the dispatcher; each delegates to
//! `Environment::Require<dyn Storage::Provider::Trait>`. Two scopes mirror VS
//! Code's storage service: workspace (`false`) for `StorageGet`/`StorageSet`,
//! global (`true`) for `StorageDelete`/`StorageKeys`/`StorageGetItems`/
//! `StorageUpdateItems` (bulk `[key,value]` tuples matching
//! `IndexedDBStorageDatabase`'s wire shape).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   handler.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod StorageDelete;

pub mod StorageGet;

pub mod StorageGetItems;

pub mod StorageKeys;

pub mod StorageSet;

pub mod StorageUpdateItems;

pub mod Router;

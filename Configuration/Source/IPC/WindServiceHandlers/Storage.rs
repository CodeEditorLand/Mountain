//! # LibraryMountain::IPC::WindServiceHandlers::Storage: persistent storage handlers
//!
//! ## Contract
//!
//! - Declares the storage handler modules `StorageDelete`, `StorageGet`,
//!   `StorageGetItems`, `StorageIsUsed`, `StorageKeys`, `StorageSet`,
//!   `StorageUpdateItems`, `RequestScope` and the `Router` dispatcher.
//! - `MUST` keep the scope split: `StorageGet`/`StorageSet` use workspace
//!   storage (`false`); `StorageDelete`/`StorageKeys` use global storage
//!   (`true`); `StorageGetItems`/`StorageUpdateItems` resolve the scope from
//!   the request's `workspace`/`applicationShared` fields through
//!   `RequestScope` (global when absent or shared).
//! - `StorageIsUsed` answers whether a requested path lies inside the active
//!   global or workspace storage directory; `Router` also exposes it.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its handler.
//! - Does not state how each child reaches storage; `StorageDelete` and
//!   `StorageKeys` call `Environment` methods directly while others use
//!   `Environment::Require`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod StorageDelete;

pub mod StorageGet;

pub mod StorageGetItems;

pub mod StorageIsUsed;

pub mod StorageKeys;

pub mod StorageSet;

pub mod StorageUpdateItems;

pub mod RequestScope;

pub mod Router;

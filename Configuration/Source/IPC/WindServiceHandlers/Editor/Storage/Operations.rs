//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Storage::Operations: Operations handlers
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one handler.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Operations/StorageDelete.rs"]
pub mod StorageDelete;

#[path = "Operations/StorageGet.rs"]
pub mod StorageGet;

#[path = "Operations/StorageGetItems.rs"]
pub mod StorageGetItems;

#[path = "Operations/StorageIsUsed.rs"]
pub mod StorageIsUsed;

#[path = "Operations/StorageKeys.rs"]
pub mod StorageKeys;

#[path = "Operations/StorageSet.rs"]
pub mod StorageSet;

#[path = "Operations/StorageUpdateItems.rs"]
pub mod StorageUpdateItems;

#[path = "Operations/StorageCompareAndSwap.rs"]
pub mod StorageCompareAndSwap;

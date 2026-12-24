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

pub mod StorageDelete;

pub mod StorageGet;

pub mod StorageGetItems;

pub mod StorageIsUsed;

pub mod StorageKeys;

pub mod StorageSet;

pub mod StorageUpdateItems;

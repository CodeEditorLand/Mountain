//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::State: lock table storage
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one state cell.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each cell.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Table;

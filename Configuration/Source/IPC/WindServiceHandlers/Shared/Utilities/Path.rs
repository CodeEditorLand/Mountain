//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path: shared utility path handlers
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one helper.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod RecentlyOpened;

pub mod PathExtraction;

pub mod UserdataDir;

pub mod EnvironmentDescriptor;

pub mod LocalhostURL;

pub mod ApplicationRoot;

pub mod FiddeeRoot;

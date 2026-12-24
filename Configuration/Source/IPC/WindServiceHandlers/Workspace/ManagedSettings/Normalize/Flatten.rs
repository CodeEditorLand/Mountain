//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize::Flatten: managed-settings flattening
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one flatten step.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each step.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ReadNested;

pub mod RemoveNested;

pub mod Flatten;

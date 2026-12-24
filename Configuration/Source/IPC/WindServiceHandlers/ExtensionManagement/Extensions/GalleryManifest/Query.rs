//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Query: gallery query commands
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one query command.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each command.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Manifest;

pub mod Extensions;

pub mod Search;

pub mod Download;

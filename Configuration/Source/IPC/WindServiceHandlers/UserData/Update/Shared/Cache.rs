//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Cache: update download cache
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one cache unit.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each unit.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Cache_Directory;

pub mod Download_Asset;

pub mod Cached_Installer;

pub mod Is_Cached;

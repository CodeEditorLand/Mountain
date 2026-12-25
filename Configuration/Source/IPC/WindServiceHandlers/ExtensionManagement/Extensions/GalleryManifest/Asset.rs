//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Asset: gallery asset access
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one asset helper.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Safe_Asset_Segment;

pub mod Asset_URL;

pub mod Asset_Identifier;

pub mod Asset_Request;

pub mod Fetch_Asset_Text;

pub mod Asset_Text;

pub mod Asset_Get;

pub mod Asset_URI;

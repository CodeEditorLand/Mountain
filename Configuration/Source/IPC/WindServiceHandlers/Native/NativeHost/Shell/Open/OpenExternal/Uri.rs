//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Uri: URI and clock helpers
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one URI helper.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod NowMillis;

pub mod SchemeOf;

pub mod ExtensionIDOf;

pub mod SchemesOf;

pub mod UriStringOf;

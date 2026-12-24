//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter::Query: extension query argument parsing
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one query helper.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Extract_Category;

pub mod Search_Arguments;

pub mod Sort_Order_Text;

pub mod Platform_Target;

pub mod Looks_Like_Platform;

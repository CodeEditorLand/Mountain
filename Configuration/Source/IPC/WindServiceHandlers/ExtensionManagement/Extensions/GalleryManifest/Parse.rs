//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Parse: gallery argument parsing
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one parser.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each parser.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Identifier_From_Value;

pub mod Identifiers_From_Args;

pub mod Version_From_Args;

pub mod Target_Platform_From_Args;

pub mod Text_Of;

pub mod Sort_Order_Text;

pub mod Looks_Like_Platform;

pub mod Search_Params;

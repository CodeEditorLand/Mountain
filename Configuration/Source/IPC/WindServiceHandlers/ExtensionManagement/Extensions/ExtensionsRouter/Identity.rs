//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter::Identity: extension identity readers
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one identity
//!   helper.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod IDs_From_Args;

pub mod Id_From_Value;

pub mod Version_From_Args;

pub mod Text_Of;

pub mod Scope_Is_Workspace;

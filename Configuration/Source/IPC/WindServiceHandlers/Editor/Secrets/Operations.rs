//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Secrets::Operations: secret operations
//!
//! ## Contract
//!
//! - `MUST` declare the children listed below; each child owns one handler.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Operations/SecretsWorkbench.rs"]
pub mod SecretsWorkbench;

//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Plan: prepared install plan re-export
//!
//! ## Contract
//!
//! - `InstallPlan` is the verified VSIX path plus the optional requested
//!   platform produced by the prepare stage and consumed by the commit stage.
//! - The type is owned by the install handler (`ExtensionInstall::Fn`) so the
//!   legacy and proactor paths share one plan shape; this module re-exports it
//!   inside the crate only.
//!
//! ## Limits
//!
//! - No definition of its own; re-export only.

pub(crate) use crate::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Fn::InstallPlan;

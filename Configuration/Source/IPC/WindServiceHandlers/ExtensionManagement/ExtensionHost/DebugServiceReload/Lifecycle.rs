//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::DebugServiceReload::Lifecycle: reload lifecycle helpers
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one lifecycle
//!   step.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each step.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Lifecycle/EmitReloadPhase.rs"]
pub mod EmitReloadPhase;

#[path = "Lifecycle/WaitForNewPID.rs"]
pub mod WaitForNewPID;

//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::DebugServiceClose::Contract: close budget and phase emit
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one close unit.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each unit.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Contract/ExitBudgetMilliseconds.rs"]
pub mod ExitBudgetMilliseconds;

#[path = "Contract/ExitPollMilliseconds.rs"]
pub mod ExitPollMilliseconds;

#[path = "Contract/EmitClosePhase.rs"]
pub mod EmitClosePhase;

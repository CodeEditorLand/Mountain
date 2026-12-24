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

pub mod ExitBudgetMilliseconds;

pub mod ExitPollMilliseconds;

pub mod EmitClosePhase;

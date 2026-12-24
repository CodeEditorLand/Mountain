//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::DebugServiceReload::Contract: reload budgets
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one reload budget.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each budget.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Contract/ReattachBudgetMilliseconds.rs"]
pub mod ReattachBudgetMilliseconds;

#[path = "Contract/RecoveryBudgetMilliseconds.rs"]
pub mod RecoveryBudgetMilliseconds;

#[path = "Contract/ReattachPollMilliseconds.rs"]
pub mod ReattachPollMilliseconds;

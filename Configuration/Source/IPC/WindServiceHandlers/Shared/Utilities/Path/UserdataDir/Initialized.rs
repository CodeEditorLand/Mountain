//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Initialized: flag
//!
//! ## Contract
//!
//! - `Const` is the `AtomicBool` first-access flag; `Ensure::Fn` swaps it to
//!   `true` and returns early when it was already `true`.
//! - `MUST` allow at most one scaffolding run per process (mechanism:
//!   `AtomicBool::swap`).
//!
//! ## Limits
//!
//! - Nothing at this level: one flag; `Ensure` owns the work it gates.

/// Whether the userdata directory has been scaffolded.
pub(crate) static Const: AtomicBool = AtomicBool::new(false);

use std::sync::atomic::AtomicBool;

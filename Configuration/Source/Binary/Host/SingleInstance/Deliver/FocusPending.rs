//! # LibraryMountain::Binary::Host::SingleInstance::Deliver::FocusPending: focus request flag
//!
//! ## Contract
//!
//! - `Static`: `AtomicBool` set when a show/focus of the primary's `main`
//!   window is requested.
//!
//! ## Limits
//!
//! - Process-wide; re-armed until the workbench is Restored.

use std::sync::atomic::AtomicBool;

pub(super) static Static:AtomicBool = AtomicBool::new(false);

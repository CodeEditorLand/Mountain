//! # LibraryMountain::Binary::Host::SingleInstance::Deliver::RequestFocus: request focus
//!
//! ## Contract
//!
//! - `Fn()`: marks the primary's `main` window for reveal/focus on the next
//!   flusher tick.
//!
//! ## Limits
//!
//! - Idempotent; focus is applied only once the workbench is Restored.

use super::FocusPending::Static as FocusPending;
use std::sync::atomic::Ordering;

/// Requests a show/focus of the primary's `main` window on the next flusher
/// tick (used by a second launch, even with no arguments).
pub fn Fn() { FocusPending.store(true, Ordering::SeqCst); }

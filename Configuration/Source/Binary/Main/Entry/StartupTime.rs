//! # LibraryMountain::Binary::Main::Entry::StartupTime: boot start timestamp
//!
//! ## Contract
//!
//! - Const: wall-clock milliseconds at the moment Fn() is entered; set once at
//!   startup; read when the first RunEvent::Ready fires. `0` means "not yet
//!   set".
//!
//! ## Limits
//!
//! - Process-wide atomic; no per-boot reset.

/// Wall-clock milliseconds at the moment `Fn()` is entered. Set once at
/// startup; read when the first `RunEvent::Ready` fires to derive elapsed
/// boot time. `0` means "not yet set".
pub static Const: AtomicU64 = AtomicU64::new(0);

use std::sync::atomic::AtomicU64;

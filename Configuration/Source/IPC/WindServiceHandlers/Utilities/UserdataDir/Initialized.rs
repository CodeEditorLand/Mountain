//! # UserdataDir::Initialized: the first-access flag
//!
//! ## What this is
//!
//! Whether the userdata directory has been scaffolded yet.
//!
//! ## What it refuses
//!
//! - A second scaffold: `Ensure` checks this flag before it creates anything,
//!   so the first access is the only one that writes.

use std::sync::atomic::AtomicBool;

pub(crate) static Const:AtomicBool = AtomicBool::new(false);

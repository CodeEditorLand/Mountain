//! # Gate::Preempt: BrowserMain control
//!
//! ## What this is
//!
//! Whether Land controls `BrowserMain.open()` entirely.
//!
//! ## What it refuses
//!
//! A shared control: `Preempt` is exclusive, nothing else opens the window.

pub fn Fn() -> bool { super::Tier::Const == "Preempt" }

//! # Gate::Own: container ownership
//!
//! ## What this is
//!
//! Whether Land owns the InstantiationService container (`Own` or `Preempt`).
//!
//! ## What it refuses
//!
//! A partial ownership: this is true only for the two levels that own it.

pub fn Fn() -> bool { matches!(super::Tier::Const, "Own" | "Preempt") }

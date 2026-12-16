//! # PostHogPlugin::Constants::Seed: the distinct-id seed
//!
//! ## What this is
//!
//! Optional pinned distinct-id seed (`Brand`). Empty means auto-generate per
//! process; populated pins the id across every process in a dev run for
//! cross-restart correlation.
//!
//! ## What it refuses
//!
//! A silent pin: an empty value is the signal to generate, so nothing is pinned
//! by accident.

pub const Const:&str = env!("Brand");

//! # PostHogPlugin::Constants::Enabled: the per-tier PostHog switch
//!
//! ## What this is
//!
//! Per-tier enable flag (`Report`). A string comparison keeps one binary from
//! needing a fork per environment.
//!
//! ## What it refuses
//!
//! A silent default: the flag is read as text and compared, never assumed true.

pub const Const:&str = env!("Report");

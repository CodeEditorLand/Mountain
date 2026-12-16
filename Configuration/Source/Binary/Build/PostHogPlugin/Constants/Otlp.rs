//! # PostHogPlugin::Constants::Otlp: the per-tier OTLP switch
//!
//! ## What this is
//!
//! Per-tier OTLP enable flag (`Emit`), mirroring `Enabled` for the OTLP pipe
//! and independent of `Disable`, so each pipe can be flipped separately during
//! diagnosis.
//!
//! ## What it refuses
//!
//! A shared switch: this one governs only OTLP.

pub const Const:&str = env!("Emit");

//! # PostHogPlugin::Constants::Capture: the master telemetry kill switch
//!
//! ## What this is
//!
//! Master telemetry kill switch (`Capture`). `false` short-circuits both
//! PostHog and OTLP regardless of their per-pipe toggles, and is distinct from
//! `.env.Land.Diagnostics`'s `Disable`, which kills polyfills and shims.
//!
//! ## What it refuses
//!
//! A partial kill: this switch stops every pipe at once.

pub const Const:&str = env!("Capture");

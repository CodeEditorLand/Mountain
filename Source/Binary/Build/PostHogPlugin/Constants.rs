//! # PostHogPlugin::Constants: build-time telemetry credentials
//!
//! ## What this is
//!
//! The values baked from `.env.Land.PostHog` through `cargo:rustc-env`. `env!`
//! always resolves at compile time, so even a clean checkout builds without a
//! populated `.env`.
//!
//! ## What it refuses
//!
//! - A runtime lookup: every value is `env!`, so what the binary carries is
//!   what its build was given.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ApiKey;

pub mod Capture;

pub mod Enabled;

pub mod Endpoint;

pub mod Host;

pub mod Otlp;

pub mod Seed;

pub mod Trace;

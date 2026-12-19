//! # Mountain::Binary::Build::PostHogPlugin::Constants: build-time telemetry credentials
//!
//! ## Contract
//!
//! - `MUST` declare the eight telemetry constant modules (`APIKey`, `Capture`,
//!   `Enabled`, `Endpoint`, `Host`, `OTLP`, `Seed`, `Trace`); each child
//!   exposes `Const` through `env!` at compile time.
//! - Refuses a runtime lookup: every child value is fixed by `env!` (mechanism:
//!   compile-time macro).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own the
//!   constants.
//! - Values come from the build environment populated from `.env.Land.PostHog`;
//!   a missing compile-time variable is a compile error.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod APIKey;

pub mod Capture;

pub mod Enabled;

pub mod Endpoint;

pub mod Host;

pub mod OTLP;

pub mod Seed;

pub mod Trace;

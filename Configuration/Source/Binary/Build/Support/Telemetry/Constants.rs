//! # LibraryMountain::Binary::Build::Support::Telemetry::Constants: build-time telemetry settings
//!
//! ## Contract
//!
//! - `MUST` declare the four telemetry constant modules (`Capture`, `Endpoint`,
//!   `OTLP`, `Trace`); each child exposes `Const` through `env!` at compile
//!   time.
//! - Refuses a runtime lookup: every child value is fixed by `env!` (mechanism:
//!   compile-time macro).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own the
//!   constants.
//! - Values come from the build environment populated from
//!   `.env.Land.Telemetry`; a missing compile-time variable is a compile error.

pub mod Capture;

pub mod Endpoint;

pub mod OTLP;

pub mod Trace;

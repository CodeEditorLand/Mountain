//! # Mountain::Binary::Service: external service startup
//!
//! ## What this is
//!
//! External service startup functions called from
//! `Binary::Main::AppLifecycle`: `VineStart` (notification broadcast),
//! `CocoonStart` (sandboxed extension host), `ConfigurationInitialize` (load
//! and validate config from disk) and `AirStart` (realtime collaboration),
//! each exposing a single async `Fn()` entry point.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own launch
//!   sequences.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Start the Vine notification broadcast service.
pub mod VineStart;

/// Start the Cocoon sandboxed-extension host service.
pub mod CocoonStart;

/// Load and validate the initial application configuration from disk.
pub mod ConfigurationInitialize;

/// Start the Air real-time collaboration service.
pub mod AirStart;

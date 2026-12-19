//! # Mountain::Binary::Build::PostHogPlugin: debug analytics
//!
//! ## Contract
//!
//! - `MUST` declare the public emitter modules (`CaptureError`,
//!   `CaptureEvent`, `CaptureHandler`, `CaptureIPC`,
//!   `HydrateRuntimeEnvironment`, `Initialize`) and crate-visible support
//!   modules (`CaptureAllowed`, `Client`, `Constants`, `DistinctID`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each emitter
//!   and support type.
//! - Modules are declared unconditionally; release builds still compile them
//!   and rely on `CaptureAllowed::Fn` returning `false` when
//!   `debug_assertions` is off.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Captures error events under the `land:mountain:error` name.
pub mod CaptureError;

/// Captures named PostHog events with optional properties.
pub mod CaptureEvent;

/// Captures IPC handler completion events.
pub mod CaptureHandler;

/// Captures `land:mountain:ipc:invoke` events with the wire method name.
pub mod CaptureIPC;

/// Hydrates the process environment from baked telemetry constants.
pub mod HydrateRuntimeEnvironment;

/// Initializes the global analytics client and emits session start.
pub mod Initialize;

/// Capture gate checking `debug_assertions` and the kill switches.
pub(crate) mod CaptureAllowed;

/// OnceLock holding the analytics client.
pub(crate) mod Client;

/// Compile-time analytics constants.
pub(crate) mod Constants;

/// Machine-stable analytics distinct ID.
pub(crate) mod DistinctID;

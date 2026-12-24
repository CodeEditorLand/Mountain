//! # LibraryMountain::Binary::Host::Debug: debug tracing infrastructure
//!
//! ## Contract
//!
//! - `MUST` declare `TraceLog` and, in debug builds only, `WebKitServer`.
//! - Refuses release `WebKitServer` compilation (mechanism:
//!   `#[cfg(debug_assertions)]`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `TraceLog` owns the `TraceStep!`
//!   macro and `WebKitServer` owns the debug HTTP surface.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Execution-path trace logging macro and supporting utilities.
pub mod TraceLog;

/// Debug-only Mountain HTTP debug server for the renderer and Cocoon proxy.
#[cfg(debug_assertions)]
pub mod WebKitServer;

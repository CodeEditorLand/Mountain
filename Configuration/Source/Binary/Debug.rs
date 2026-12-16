//! # Binary::Debug
//!
//! Debug tracing infrastructure for the Mountain binary.
//! Exports the `TraceLog` module which provides the `TraceStep!` macro
//! for annotated execution-path logging; all output is gated behind the
//! active log level and compiles to a no-op in release builds.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Execution-path trace logging macro and supporting utilities.
pub mod TraceLog;

#[cfg(debug_assertions)]
pub mod WebkitServer;

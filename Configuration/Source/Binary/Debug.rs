//! # Mountain::Binary::Debug: debug tracing infrastructure
//!
//! ## What this is
//!
//! Debug tracing for the Mountain binary: `TraceLog` provides the `TraceStep!`
//! macro for annotated execution-path logging (output gated behind the active
//! log level, no-op in release), plus `WebkitServer` under
//! `debug_assertions`.
//!
//! ## What it refuses
//!
//! - Release output: `TraceStep!` compiles to a no-op in release builds.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Execution-path trace logging macro and supporting utilities.
pub mod TraceLog;

#[cfg(debug_assertions)]
pub mod WebkitServer;

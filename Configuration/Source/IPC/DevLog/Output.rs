//! # LibraryMountain::IPC::DevLog::Output: path, dedup and sink helpers
//!
//! Router for the dev-log output children; each child owns its contract.

#[path = "Path.rs"]
pub mod Path;

#[cfg(any(feature = "DevLog", feature = "Telemetry"))]
#[path = "Dedup.rs"]
pub mod Dedup;

#[cfg(any(feature = "DevLog", feature = "Telemetry"))]
#[path = "EmitOTLPSpan.rs"]
pub mod EmitOTLPSpan;

#[path = "Sink.rs"]
pub mod Sink;

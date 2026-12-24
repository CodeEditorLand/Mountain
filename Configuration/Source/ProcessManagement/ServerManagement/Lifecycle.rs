//! # LibraryMountain::ProcessManagement::ServerManagement::Lifecycle: server process lifecycle
//!
//! ## Contract
//!
//! - Declares `Fn` (launch), `ForwardIO`, `ServerState`, `SharedState`,
//!   `Status` and `Stop`.
//! - `MUST` keep each helper at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation or
//!   state cell.

/// Launches the vanilla Node server.
pub mod Fn;

/// Forwards child stdout/stderr to the dev log.
pub mod ForwardIO;

/// Running server state.
pub mod ServerState;

/// Shared server process state.
pub mod SharedState;

/// Current server PID and URL.
pub mod Status;

/// Kills the stored server child.
pub mod Stop;

//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch::SweepStaleCocoon: pre-boot port sweep
//!
//! ## Contract
//!
//! - `Fn(<Port>)`: TCP-probes `127.0.0.1:<Port>`; when a listener answers,
//!   resolves its PID via `lsof -nP -iTCP:<Port> -sTCP:LISTEN -t`, sends
//!   SIGTERM, waits 500 ms, and sends SIGKILL if the PID is still alive.
//! - `MUST` skip any resolved PID equal to Mountain's own process id.
//! - `MUST` run the blocking probe/kill sequence under `block_in_place` on a
//!   multi-thread Tokio runtime, and inline otherwise.
//! - Refuses a clean port, missing `lsof`, non-zero `lsof` exit, or no PID by
//!   logging and returning without killing (mechanism: `Result`/`match` early
//!   returns).
//!
//! ## Limits
//!
//! - Best-effort only: a failure does not abort Mountain boot; an EADDRINUSE
//!   may still surface later from Cocoon's bootstrap.
//! - Does not guarantee the listener dies; the `kill` status is ignored.
//! - Does not verify a resolved PID belongs to Cocoon beyond excluding
//!   Mountain's own PID.
//!
//! Implementation detail: `SweepBlocking::Fn` is a private helper used only by
//! `Fn::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Sweeps a stale listener on `Port` before Cocoon boots.
pub mod Fn;

/// TCP-probes `Port`, resolves any listener PID via `lsof`, and kills it.
mod SweepBlocking;

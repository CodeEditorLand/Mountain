//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch::SweepStaleCocoon: pre-boot verified stale-owner sweep
//!
//! ## Contract
//!
//! - `Fn(<Port>, <NodeBinary>, <ScriptPath>)`: asks the shared
//!   `Hosted::Platform::Process::Sweep::Sweep_Listener::Fn` owner for the listeners on
//!   `Port` and terminates only owners whose image basename matches the
//!   resolved Node binary, whose command line contains the resolved bootstrap
//!   script path, and whose creation time is strictly older than this Mountain
//!   process. Every other listener is reported with its verdict and left
//!   running: there is no blind port kill and no `lsof`/`kill` shell-out.
//! - `MUST` skip any resolved PID equal to Mountain's own process id (the
//!   shared classifier returns `SelfProcess`).
//! - `MUST` run the blocking sweep under `block_in_place` on a multi-thread
//!   Tokio runtime, and inline otherwise.
//! - Refuses a clean port, an unavailable creation-time bound or an unreadable
//!   Node image by logging and returning without killing (mechanism:
//!   `Result`/`match` early returns in `SweepBlocking::Fn`).
//!
//! ## Limits
//!
//! - Best-effort only: a failure does not abort Mountain boot; an EADDRINUSE
//!   may still surface later from Cocoon's bootstrap.
//! - Does not guarantee a verified stale listener dies; the shared report
//!   records whether termination left it dead.
//! - A listener that cannot be verified (protected process, unreadable command
//!   line or creation time, or a different bootstrap/script path) is left
//!   running.
//!
//! Implementation detail: `SweepBlocking::Fn` is a private helper used only by
//! `Fn::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Sweeps a verified stale Cocoon listener on `Port` before Cocoon boots.
pub mod Fn;

/// Verifies listener ownership and terminates only a stale Cocoon owner.
mod SweepBlocking;

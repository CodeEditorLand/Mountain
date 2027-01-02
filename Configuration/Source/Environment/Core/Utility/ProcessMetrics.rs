//! # LibraryMountain::Environment::Core::Utility::ProcessMetrics: process memory and CPU sampling
//!
//! ## Contract
//!
//! - `Memory() -> Option<(u64, u64, u64)>`: returns `(private, shared,
//!   resident)` bytes for the current process from `ps` (macOS), `tasklist`
//!   (Windows) or `/proc/self/statm` (Linux); `None` when the probe fails.
//! - `ResidentMegabytes() -> f64`: resident bytes in MiB, `0.0` on failure.
//! - `CPUPercent() -> f64`: average CPU percentage since process start from
//!   `Hosted::Platform::Process::Usage::Read::Fn().CPU_Millis` over the
//!   `Hosted::Platform::Process::Native::Current_Created_At::Fn()` to system-now
//!   elapsed interval on Windows, Linux and macOS; `0.0` on failure or
//!   unsupported platforms.
//! - Refuses a failed probe or unsupported platform with `None` or `0.0`
//!   (mechanism: `Option`/`match`), never a fabricated figure.
//!
//! ## Limits
//!
//! - On macOS and Windows `private` is reported as `resident` and `shared` as
//!   `0`.
//! - CPU is an average since process start, not an instantaneous sample; the
//!   owner path floors cumulative CPU to whole milliseconds against the
//!   creation-to-now millisecond interval, so a multi-threaded process can
//!   report more than 100 percent. Linux memory assumes 4096-byte pages.
//! - Shells out to `ps`/`tasklist` on macOS and Windows through the shared
//!   `Hosted::Process::Run::Block` command runner (bounded capture, hidden
//!   console, tree kill); no raw `std::process::Command`.
//! - Owner gap: `Hosted::Platform::Process::Usage::Read::Fn` reports cumulative CPU
//!   and peak (high-water) working set only, not current private/shared/resident
//!   bytes; memory probes therefore stay on `ps`/`tasklist` instead of Usage.
//!
//! Because: one probe feeds both process memory queries and status metrics.

/// Memory.
pub mod Memory;

/// ResidentMegabytes.
pub mod ResidentMegabytes;

/// CPUPercent.
pub mod CPUPercent;

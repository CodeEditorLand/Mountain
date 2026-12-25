//! # LibraryMountain::Binary::Host::SingleInstance::Startup: claim or forward
//!
//! ## Contract
//!
//! - `Claim::Fn() -> ClaimOutcome::Enum`: runs before CLI parsing and before
//!   the Tokio runtime exists.
//!   - `Primary(Guard::Struct)`: bound a loopback listener, published the
//!     lockfile atomically, started the accept thread (`Listen::Start::Fn`) and
//!     returned the guard that releases the lockfile on drop.
//!   - `Secondary`: an existing primary accepted the forwarded argv over the
//!     loopback channel; the caller returns from `Entry::Boot::Fn` (exit code
//!     0).
//!   - `Bypass`: no guard is installed and the process boots normally. Chosen
//!     for CLI query flags (`--help`, `-h`, `--version`, `-V`, `help`), an
//!     explicit `MountainSingleInstance=Off` opt-out, or when the listener or
//!     lockfile cannot be created (never block startup on the guard).
//! - `MUST` forward raw argv (with relative path arguments absolutised against
//!   the second instance's working directory) so file paths, `land://`,
//!   `fiddee://` and `vscode://`-style URIs reach the primary's parser.
//! - `MUST` remove a stale lockfile only when the loopback handshake proves the
//!   recorded primary is gone (`SendFailure::Enum::Stale`) and the record is
//!   still the one that was read.
//! - Refuses a duplicate launch when the primary is alive but slow to
//!   acknowledge (`SendFailure::Enum::Busy`): exits as `Secondary` without
//!   replacing the lockfile.
//!
//! ## Limits
//!
//! - Reads `MountainSingleInstance` from the process environment only; a value
//!   set in `.env.Land` is loaded later and does not affect the claim.
//! - A lockfile that stays unreadable after three retries is removed as
//!   garbage; a concurrent fallback publish is retried before that.
//! - On exhausted retries the process continues as primary without a guard
//!   rather than refusing to start.
//! - Loopback TCP is the transport on every OS; Windows named pipes and Unix
//!   domain sockets are not used.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Outcome of the startup single-instance claim.
pub mod ClaimOutcome;

/// Claim the lock or forward argv to the running primary.
pub mod Claim;

/// Whether single-instance is explicitly disabled.
pub mod IsDisabled;

/// Whether a token is a local CLI query flag.
pub mod IsQueryFlag;

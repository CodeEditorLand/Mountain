//! # LibraryMountain::ProcessManagement::CocoonManagement::State::Cells: WebSocket and supervisor-backed PID/exit read models
//!
//! ## Contract
//!
//! - Declares `CocoonWSPortCell`, `CocoonWSSecretCell`, `GetCocoonPID` and `Last_Exit`.
//! - PID and last exit read the shared `"cocoon"` supervisor snapshot directly; no mirror cells remain.
//!
//! ## Limits
//!
//! - Declaration-only category router.

/// Per-spawn WebSocket port cell.
#[path = "CocoonWSPortCell.rs"]
pub mod CocoonWSPortCell;

/// Per-spawn WebSocket shared-secret cell.
#[path = "CocoonWSSecretCell.rs"]
pub mod CocoonWSSecretCell;

/// Reads the Cocoon PID from the shared supervisor snapshot.
#[path = "GetCocoonPID.rs"]
pub mod GetCocoonPID;

/// Reads the last Cocoon exit from the shared supervisor snapshot.
#[path = "Last_Exit.rs"]
pub mod Last_Exit;

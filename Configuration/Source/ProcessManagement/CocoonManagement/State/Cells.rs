//! # LibraryMountain::ProcessManagement::CocoonManagement::State::Cells: WebSocket, PID and exit cells
//!
//! Router for the WebSocket, PID and exit cells and accessors; each child owns
//! one cell or accessor.

/// Per-spawn WebSocket port cell.
#[path = "CocoonWSPortCell.rs"]
pub mod CocoonWSPortCell;

/// Per-spawn WebSocket shared-secret cell.
#[path = "CocoonWSSecretCell.rs"]
pub mod CocoonWSSecretCell;

/// Last-known Cocoon child PID.
#[path = "CocoonPID.rs"]
pub mod CocoonPID;

/// Last observed Cocoon child exit.
#[path = "LastExit.rs"]
pub mod LastExit;

/// Reads the mirrored Cocoon PID.
#[path = "GetCocoonPID.rs"]
pub mod GetCocoonPID;

/// Records the Cocoon child exit.
#[path = "Record_Exit.rs"]
pub mod Record_Exit;

/// Reads the last recorded Cocoon exit.
#[path = "Last_Exit.rs"]
pub mod Last_Exit;

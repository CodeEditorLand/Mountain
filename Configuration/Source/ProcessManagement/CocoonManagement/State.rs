//! # LibraryMountain::ProcessManagement::CocoonManagement::State: health, WebSocket and supervisor-backed PID/exit state
//!
//! ## Contract
//!
//! - Declares the shared health state cell (`CocoonHealth`) and the WebSocket/supervisor read models
//!   (`CocoonWSPortCell`, `CocoonWSSecretCell`, `GetCocoonPID`, `Last_Exit`).
//! - `GetCocoonPID` and `Last_Exit` read the shared `"cocoon"` supervisor snapshot; no PID/exit mirror cells remain.
//! - The child process lifecycle, restart budget, suppression/force flags and log/exit correlation live in
//!   `Hosted::Platform::Process::Supervisor` under `"cocoon"`.
//!
//! ## Limits
//!
//! - Declaration-only category router; each child owns one type, cell or accessor.
//!
//! Schema index: this file declares its categories and holds no definition of its own.

pub mod Process;

pub mod Cells;

pub use Process::*;

pub use Cells::*;

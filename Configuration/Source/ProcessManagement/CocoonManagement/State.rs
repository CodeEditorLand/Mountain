//! # LibraryMountain::ProcessManagement::CocoonManagement::State: lifecycle and health state
//!
//! ## Contract
//!
//! - Declares the process-state type (`CocoonProcessState`), the shared state
//!   cells (`CocoonState`, `CocoonHealth`, `CocoonPID`, `LastExit`,
//!   `CocoonWSPortCell`, `CocoonWSSecretCell`) and the PID/exit accessors
//!   (`GetCocoonPID`, `Record_Exit`, `Last_Exit`).
//! - `MUST` keep each cell and accessor at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one type, cell
//!   or accessor.
//!
//! ## Categories
//!
//! - `Process` groups process state, shared state and health:
//!   `CocoonProcessState`, `CocoonState` and `CocoonHealth`.
//! - `Cells` groups the WebSocket/PID/exit cells and accessors:
//!   `CocoonWSPortCell`, `CocoonWSSecretCell`, `CocoonPID`, `LastExit`,
//!   `GetCocoonPID`, `Record_Exit` and `Last_Exit`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`State::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Process;

pub mod Cells;

pub use Process::*;

pub use Cells::*;

//! # LibraryMountain::ProcessManagement::CocoonManagement::State: health, PID and exit state
//!
//! ## Contract
//!
//! - Declares the shared health state cell (`CocoonHealth`) and the mirrored
//!   PID/exit cells and accessors (`CocoonPID`, `LastExit`, `GetCocoonPID`,
//!   `Record_Exit`, `Last_Exit`).
//! - `MUST` keep each cell and accessor at its declared module path.
//! - The child process lifecycle, restart budget, suppression/force flags and
//!   log/exit correlation live in the one owner
//!   `Hosted::Platform::Process::Supervisor` under the `"cocoon"` name; this
//!   category mirrors only what IPC readers need without locking that owner.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one type, cell or
//!   accessor.
//!
//! ## Categories
//!
//! - `Process` groups the health cell: `CocoonHealth`.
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

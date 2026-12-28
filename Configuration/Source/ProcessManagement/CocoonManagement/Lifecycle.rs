//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle: Cocoon lifecycle operations
//!
//! ## Contract
//!
//! - Declares the lifecycle operations: `InitializeCocoon`, `HardKillCocoon`,
//!   `HardKillCocoonImpl`, `SuppressRestart`, `PrepareReloadRestart`,
//!   `CancelReloadRestart`, `AllowRestart`, `ScheduleReloadRestart` and
//!   `PollCocoonExit`.
//! - `MUST` keep each operation at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.
//!
//! ## Categories
//!
//! - `Control` groups start, restart and kill controls: `InitializeCocoon`,
//!   `AllowRestart`, `SuppressRestart`, `PrepareReloadRestart`,
//!   `CancelReloadRestart`, `HardKillCocoon` and `HardKillCocoonImpl`.
//! - `Monitor` groups reload scheduling and child polling:
//!   `ScheduleReloadRestart` and `PollCocoonExit`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Lifecycle::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Control;

pub mod Monitor;

pub use Control::*;

pub use Monitor::*;

//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers: debug provider helper categories
//!
//! ## Categories
//!
//! - `Messages` groups the DAP message observation leaves: `ObserveDapMessage`,
//!   `ResolveDapResponse`, `IsStandardDapEvent` and `SessionDtoOf`.
//! - `Session` groups the debug session fan-out and adapter-exit leaves:
//!   `BreakpointDeltaRecord`, `FanOutActiveDebugSession`,
//!   `FanOutBreakpointsChanged`, `HandleAdapterExit`, `NowMillis` and
//!   `SessionValue`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Helpers::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Messages;

pub mod Session;

pub use Messages::*;

pub use Session::*;

//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Test: terminal provider unit tests
//!
//! ## Contract
//!
//! - One leaf per test; the fan-out payload tests compile only with the
//!   `ReactorTerminalFanout` feature.
//!
//! ## Limits
//!
//! - Pure unit tests; no runtime or PTY setup.

#[cfg(feature = "ReactorTerminalFanout")]
mod FanoutPayloadShapesAreUnchanged;

#[cfg(feature = "ReactorTerminalFanout")]
mod ValidUTF8BorrowsTheChunk;

mod SetEnvironmentVariableCollapsesCaseVariantsOnWindows;

mod RemoveEnvironmentVariableMatchesEveryCaseVariantOnWindows;

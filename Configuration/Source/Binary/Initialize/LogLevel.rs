//! # LibraryMountain::Binary::Initialize::LogLevel: application log level resolution
//!
//! ## Contract
//!
//! - `Resolve::Fn() -> LevelFilter`: returns `RUST_LOG`
//!   (`Common::Probe::Diagnostics::Preview::Variable_RUST_LOG::Const`) when it parses as a
//!   `LevelFilter`, otherwise the build-type default.
//! - `GetDefault::Fn() -> LevelFilter`: returns `Debug` in debug builds and `Info`
//!   in release builds.
//!
//! ## Limits
//!
//! - An unparseable `RUST_LOG` is ignored in favour of the default.
//! - `Cohesive mechanism:` `Resolve::Fn` and `GetDefault::Fn` share the build-type
//!   default; splitting them would duplicate the `cfg!(debug_assertions)`
//!   choice.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Resolve the application log level.
pub mod Resolve;

/// Get the default log level for the current build type.
pub mod GetDefault;

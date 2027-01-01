//! # LibraryMountain::Binary::Initialize::LogLevel::GetDefault: build-type default log level
//!
//! ## Contract
//!
//! - `Fn() -> LevelFilter`: returns `Debug` in debug builds and `Info` in
//!   release builds.
//!
//! ## Limits
//!
//! - Depends only on `cfg!(debug_assertions)`.

/// Get the default log level for the current build type.
///
/// Returns `Debug` in debug builds and `Info` in release builds.
pub fn Fn() -> LevelFilter {

	if cfg!(debug_assertions) { LevelFilter::Debug } else { LevelFilter::Info }
}

use log::LevelFilter;

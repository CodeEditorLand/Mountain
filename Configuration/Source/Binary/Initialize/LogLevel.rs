//! # LibraryMountain::Binary::Initialize::LogLevel: application log level resolution
//!
//! ## Contract
//!
//! - `Resolve() -> LevelFilter`: returns `RUST_LOG`
//!   (`Common::Probe::Diagnostics::Variable_RUST_LOG`) when it parses as a
//!   `LevelFilter`, otherwise the build-type default.
//! - `GetDefault() -> LevelFilter`: returns `Debug` in debug builds and `Info`
//!   in release builds.
//!
//! ## Limits
//!
//! - An unparseable `RUST_LOG` is ignored in favour of the default.
//! - `Cohesive mechanism:` `Resolve` and `GetDefault` share the build-type
//!   default; splitting them would duplicate the `cfg!(debug_assertions)`
//!   choice.

use log::LevelFilter;

use Common::Probe::Diagnostics;

/// Resolve the application log level.
///
/// Resolves the log level from the `RUST_LOG` environment variable, falling
/// back to the build-type default (`Debug` in debug, `Info` in release).
pub fn Resolve() -> LevelFilter {

	std::env::var(Diagnostics::Variable_RUST_LOG)
		.ok()
		.and_then(|s| s.parse::<LevelFilter>().ok())
		.unwrap_or(if cfg!(debug_assertions) {
			LevelFilter::Debug
		} else {
			LevelFilter::Info
		})
}

/// Get the default log level for the current build type.
///
/// Returns `Debug` in debug builds and `Info` in release builds.
pub fn GetDefault() -> LevelFilter {

	if cfg!(debug_assertions) { LevelFilter::Debug } else { LevelFilter::Info }
}

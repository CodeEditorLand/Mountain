//! # Mountain::Binary::Initialize::LogLevel
//!
//! ## What this is
//!
//! Resolves the application log level: `RUST_LOG` if parseable, otherwise
//! `Debug` in debug builds and `Info` in release; `GetDefault` exposes the
//! build-type default.
//!
//! ## What it refuses
//!
//! - An unparseable `RUST_LOG`: ignored in favour of the default.

use log::LevelFilter;

/// Resolve the application log level.
///
/// Resolves the log level from the RUST_LOG environment variable,
/// falling back to platform-appropriate defaults.
///
/// # Returns
///
/// Returns the resolved log level.
pub fn Resolve() -> LevelFilter {
	let EnvironmentLogLevel = std::env::var("RUST_LOG")
		.ok()
		.and_then(|s| s.parse::<LevelFilter>().ok());

	let DefaultLogLevel = if cfg!(debug_assertions) {
		LevelFilter::Debug
	} else {
		LevelFilter::Info
	};

	EnvironmentLogLevel.unwrap_or(DefaultLogLevel)
}

/// Get the default log level for the current build type.
///
/// Returns the default log level based on whether this is a debug
/// or release build.
///
/// # Returns
///
/// Returns the default log level.
pub fn GetDefault() -> LevelFilter {
	if cfg!(debug_assertions) { LevelFilter::Debug } else { LevelFilter::Info }
}

//! # LibraryMountain::Binary::Initialize::LogLevel::Resolve: resolve the log level
//!
//! ## Contract
//!
//! - `Fn() -> LevelFilter`: returns `RUST_LOG`
//!   (`Common::Probe::Diagnostics::Preview::Variable_RUST_LOG::Const`) when it
//!   parses as a `LevelFilter`, otherwise the build-type default.
//!
//! ## Limits
//!
//! - An unparseable `RUST_LOG` is ignored in favour of the default.

/// Resolve the application log level.
///
/// Resolves the log level from the `RUST_LOG` environment variable, falling
/// back to the build-type default (`Debug` in debug, `Info` in release).
pub fn Fn() -> LevelFilter {

	Hosted::Environment::Read::String(
		Diagnostics::Preview::Variable_RUST_LOG::Const,
	)
	.and_then(|s| s.parse::<LevelFilter>().ok())
	.unwrap_or(if cfg!(debug_assertions) {
		LevelFilter::Debug
	} else {
		LevelFilter::Info
	})
}

use log::LevelFilter;

use Common::Probe::Diagnostics;

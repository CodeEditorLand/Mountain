//! # LibraryMountain::Binary::Initialize::StateBuild::StateBuildConfig::ImplDefault: default config
//!
//! ## Contract
//!
//! - `Default for Struct`: `enable_snapshots` false; `strict_validation` and
//!   `verbose_logging` true under the `Debug` feature and false otherwise.
//!
//! ## Limits
//!
//! - Compile-time feature selection only; no runtime override.

impl Default for StateBuildConfiguration {
	fn default() -> Self {
		Self {
			enable_snapshots: false,

			#[cfg(feature = "Debug")]
			strict_validation: true,

			#[cfg(not(feature = "Debug"))]
			strict_validation: false,

			#[cfg(feature = "Debug")]
			verbose_logging: true,

			#[cfg(not(feature = "Debug"))]
			verbose_logging: false,
		}
	}
}

use super::StateBuildConfiguration;

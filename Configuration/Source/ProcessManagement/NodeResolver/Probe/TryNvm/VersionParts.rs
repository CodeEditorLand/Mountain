//! # LibraryMountain::ProcessManagement::NodeResolver::Probe::TryNvm::VersionParts: version component parsing
//!
//! ## Contract
//!
//! - `Fn(Version) -> Vec<u64>`: splits a version directory name on `.` after
//!   trimming whitespace and a leading `v`, parses the leading ASCII digits of
//!   each component and yields `0` for non-numeric components.
//!
//! ## Limits
//!
//! - Does not validate component count or reject extra components;
//!   `CompareVersions::Fn` zero-pads the shorter side.

/// Numeric `major.minor.patch` components of a version directory name.
pub(super) fn Fn(Version: &str) -> Vec<u64> {
	Version
		.trim()
		.trim_start_matches('v')
		.split('.')
		.map(|Part| {
			{
				let Eliminated: String = Part
					.chars()
					.take_while(|Character| Character.is_ascii_digit())
					.collect();

				Eliminated
			}
			.parse::<u64>()
			.unwrap_or(0)
		})
		.collect()
}

//! # LibraryMountain::ProcessManagement::NodeResolver::Probe::TryNvm::CompareVersions: numeric version ordering
//!
//! ## Contract
//!
//! - `Fn(A, B) -> Ordering`: compares numeric `major.minor.patch` components
//!   left to right with zero padding, then falls back to lexicographic
//!   comparison of the original names on a numeric tie.
//!
//! ## Limits
//!
//! - Non-numeric or prerelease directory names rank by their numeric prefix and
//!   then lexicographically.

/// Compares two version directory names numerically, then lexicographically.
pub(super) fn Fn(A: &str, B: &str) -> std::cmp::Ordering {
	let PartsA = VersionParts::Fn(A);

	let PartsB = VersionParts::Fn(B);

	let Count = PartsA.len().max(PartsB.len());

	for Index in 0..Count {
		let Left = PartsA.get(Index).copied().unwrap_or(0);

		let Right = PartsB.get(Index).copied().unwrap_or(0);

		if Left != Right {
			return Left.cmp(&Right);
		}
	}

	A.cmp(B)
}

/// Proves numeric ordering beats lexicographic ordering.
#[cfg(test)]
mod Tests {
	use std::cmp::Ordering;

	use super::Fn;

	/// Asserts numeric ordering beats lexicographic ordering.
	#[test]
	fn NumericVersionsOrderSemanticallyNotLexicographically() {
		assert_eq!(Fn("v20.10.0", "v20.9.0"), Ordering::Greater);

		assert_eq!(Fn("v9.0.0", "v20.0.0"), Ordering::Less);

		assert_eq!(Fn("v20.11.0", "v20.11.0"), Ordering::Equal);

		assert_eq!(Fn("20.11.1", "v20.11.0"), Ordering::Greater);
	}
}

use super::VersionParts;

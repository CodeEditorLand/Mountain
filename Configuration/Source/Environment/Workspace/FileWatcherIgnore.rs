//! # LibraryMountain::Environment::Workspace::FileWatcherIgnore: file watcher ignore filter
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> bool`: returns `true` when `Path` contains a default
//!   build/metadata segment (`target`, `Target`, `node_modules`,
//!   `.git/objects`, `.git/lfs`, `.DS_Store`, `dist`, `.next`, `.turbo`,
//!   `.astro`, `.parcel-cache`, `.vite`, `.cache`, `coverage`, `__snapshots__`)
//!   or a colon-separated `WatchIgnore` override segment.
//! - `MUST` match single segments only at separator boundaries and composite
//!   needles with separator gating.
//! - `WatchIgnore=""` disables filtering and returns `false` (mechanism:
//!   `match` on the env var producing an empty list).
//! - `MUST NOT` match `.git/index`, `.git/HEAD` or ordinary user source paths
//!   under the default segments.
//!
//! ## Limits
//!
//! - The override is resolved once per process and cached; later environment
//!   changes are not observed.
//! - Matching is case-sensitive.
//!
//! Cohesive mechanism: DefaultIgnoreSegments, IgnoreSegments, Fn and
//! Path_ContainsSegment form one ignore matcher.









/// Proves the default ignore segments match build churn and leave Git
/// metadata and user sources alone.
#[cfg(test)]
mod Test {

	/// `Target` segments are ignored in cargo build paths.
	#[test]
	fn TargetSegmentMatchesCargoBuildPath() {
		assert!(Fn::Fn("/Volumes/CORSAIR/Land/Target/debug/build/foo-abc/\
		            build_script.rcgu.o"));
	}

	/// A directory named `target-info` is not an exact segment match for
	/// `target`/`Target`.
	#[test]
	fn TargetSegmentDoesNotMatchUnrelatedSubstring() {
		assert!(!Fn::Fn("/Volumes/CORSAIR/Land/target-info/source.ts"));
	}

	/// `node_modules` segments are ignored.
	#[test]
	fn NodeModulesMatches() {
		assert!(Fn::Fn("/repo/node_modules/.bin/eslint"));
	}

	/// `.git/objects` is ignored as a composite segment.
	#[test]
	fn GitObjectsCompositeMatches() {
		assert!(Fn::Fn("/repo/.git/objects/ab/cdef1234"));
	}

	/// `.git/index` and `.git/HEAD` are not ignored.
	#[test]
	fn GitIndexNotIgnored() {
		assert!(!Fn::Fn("/repo/.git/index"));

		assert!(!Fn::Fn("/repo/.git/HEAD"));
	}

	/// Ordinary source files are not ignored.
	#[test]
	fn UserSourceFileNotIgnored() {
		assert!(!Fn::Fn("/repo/Source/Application/Foo.ts"));
	}

	use super::*;
}

/// DefaultIgnoreSegments.
pub mod DefaultIgnoreSegments;

/// IgnoreSegments.
pub mod IgnoreSegments;

/// Fn.
pub mod Fn;

/// Path_ContainsSegment.
pub mod Path_ContainsSegment;

use std::sync::OnceLock;

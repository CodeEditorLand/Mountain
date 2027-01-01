//! # LibraryMountain::Environment::Workspace::FileWatcherIgnore: file watcher ignore filter
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> bool`: returns `true` when `Path` contains a default
//!   build/metadata segment (`target`, `Target`, `node_modules`,
//!   `.git/objects`, `.git/lfs`, `.DS_Store`, `dist`, `.next`, `.turbo`,
//!   `.astro`, `.parcel-cache`, `.vite`, `.cache`, `coverage`, `__snapshots__`)
//!   or a colon-separated `WatchIgnore` override segment.
//! - The default segment table and the boundary matcher are owned by
//!   `Hosted::Watch::Ignore` (`Default_Segments`, `Fn`); this module only
//!   resolves the `WatchIgnore` override and delegates to that shared owner.
//! - `WatchIgnore=""` disables filtering and returns `false` (mechanism:
//!   `match` on the env var producing an empty list).
//! - `MUST NOT` match `.git/index`, `.git/HEAD` or ordinary user source paths
//!   under the default segments.
//!
//! ## Limits
//!
//! - `WatchIgnore` is read on every event (the resolved list is cached per raw
//!   value), so the environment lookup itself is still paid per event.
//! - Matching is ASCII case-insensitive on Windows and case-sensitive
//!   elsewhere; non-ASCII case folding is not applied.
//!
//! Cohesive mechanism: IgnoreSegments resolves the active segment list and
//! Fn applies the shared `Hosted::Watch::Ignore::Fn_Owned` predicate to it.

/// Proves the default ignore segments match build churn and leave Git
/// metadata and user sources alone.
#[cfg(test)]
mod Test {
	/// `Target` segments are ignored in cargo build paths.
	#[test]
	fn TargetSegmentMatchesCargoBuildPath() {
		assert!(Fn::Fn(
			"/Volumes/CORSAIR/Land/Target/debug/build/foo-abc/\
		            build_script.rcgu.o"
		));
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

	/// An ignored segment at the first path component is still a boundary
	/// match, and a composite needle at the start matches too.
	#[test]
	fn LeadingIgnoredSegmentMatches() {
		assert!(Fn::Fn("/target/debug/app.exe"));

		assert!(Fn::Fn(".git/objects/ab/cdef1234"));

		assert!(!Fn::Fn("/target-info/source.ts"));
	}

	/// Ordinary source files are not ignored.
	#[test]
	fn UserSourceFileNotIgnored() {
		assert!(!Fn::Fn("/repo/Source/Application/Foo.ts"));
	}

	/// On Windows the default segments match regardless of path casing.
	#[cfg(windows)]
	#[test]
	fn WindowsCaseInsensitiveSegmentsMatch() {
		assert!(Fn::Fn("C:\\Repo\\NODE_MODULES\\pkg\\index.js"));

		assert!(Fn::Fn("C:\\Repo\\.GIT\\OBJECTS\\ab\\cdef"));

		assert!(Fn::Fn("C:\\Repo\\TARGET\\debug\\app.exe"));

		assert!(!Fn::Fn("C:\\Repo\\.git\\index"));
	}

	/// `WatchIgnore` overrides resolve from the raw value, with an empty
	/// string disabling filtering.
	#[test]
	fn WatchIgnoreOverrideSegmentsResolve() {
		assert!(IgnoreSegments::SegmentsOf(Some("")).is_empty());

		assert_eq!(
			IgnoreSegments::SegmentsOf(Some(" build : tmp ")),

			vec!["build".to_string(), "tmp".to_string()]
		);

		assert!(
			IgnoreSegments::SegmentsOf(None)
				.iter()
				.any(|Segment| Segment == "node_modules")
		);
	}

	use super::*;
}

/// IgnoreSegments.
pub mod IgnoreSegments;

/// Fn.
pub mod Fn;

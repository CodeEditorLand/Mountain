//! # LibraryMountain::IPC::ReactorConformance::Test::GapInventoryIsObserved: gap inventories observe real oracles
//!
//! ## Contract
//!
//! - `VSCode::GapSuites()` returns the four diagnostic suites in fixed order:
//!   `VSCode::FileSystemGaps`, `VSCode::ConfigurationGaps`,
//!   `VSCode::WorkspaceGaps` and `VSCode::StorageGaps`.
//! - The Workspace gap inventory keeps its two entries and surfaces and
//!   re-emits the real `VSCode::Workspace` oracle checks, so both entries pass
//!   exactly when the real checks pass.
//! - The Storage gap inventory keeps its three entries and surfaces and
//!   re-emits the real `VSCode::Storage` oracle checks: `Passed` when
//!   `ReactorMementos` is compiled, `Unsupported` (never a silent `Passed`)
//!   when the memento reactor feature is absent.
//! - Gap suites remain excluded from `VSCode::Suites()` and never certify.
//!
//! ## Limits
//!
//! - The Filesystem and Configuration gap inventories are intentionally
//!   diagnostic divergences; this test does not assert their verdicts beyond
//!   suite identity.

use Reactor::Conformance::Suite;

/// Check names and surfaces of the Workspace gap inventory, in fixed order.
const WORKSPACE:[(&str, &str); 2] = [
	(
		"VSCode::Workspace::toWorkspaceFolders/relative-resolution-and-dedupe",
		"VSCode::Workspace::toWorkspaceFolders",
	),
	(
		"VSCode::Workspace::getWorkspaceScope/workspace-file-or-folder-or-empty",
		"VSCode::Workspace::getWorkspaceScope",
	),
];

/// Check names and surfaces of the Storage gap inventory, in fixed order.
const STORAGE:[(&str, &str); 3] = [
	(
		"VSCode::Storage::StorageService/target-filtered-keys",
		"VSCode::Storage::StorageService",
	),
	(
		"VSCode::Storage::StorageService/change-events",
		"VSCode::Storage::StorageService",
	),
	(
		"VSCode::Storage::StorageService/store-immediately",
		"VSCode::Storage::StorageService",
	),
];

/// Assert one delegated gap suite preserves its entries and surfaces.
fn Assert_Entries(Suite:&Suite, Expected:&[(&str, &str)], Family:&str) {
	assert_eq!(Suite.family, Family);

	assert_eq!(Suite.len(), Expected.len());

	for (Check, (Name, Surface)) in Suite.checks().iter().zip(Expected.iter()) {
		assert_eq!(Check.name, *Name);

		assert_eq!(Check.surface, *Surface);

		assert_eq!(Check.family, Family);
	}
}

#[test]
fn Fn() {
	let Suites = crate::IPC::ReactorConformance::VSCode::GapSuites();

	let Names:Vec<&str> =
		Suites.iter().map(|Suite| Suite.name.as_str()).collect();

	assert_eq!(
		Names,
		vec![
			"VSCode::FileSystemGaps",
			"VSCode::ConfigurationGaps",
			"VSCode::WorkspaceGaps",
			"VSCode::StorageGaps",
		]
	);

	let Workspace = &Suites[2];

	Assert_Entries(Workspace, &WORKSPACE, "VSCode::Workspace");

	for Check in Workspace.checks() {
		assert!(
			Check.is_passed(),
			"workspace gap entry {} did not observe a passing real oracle: {:?}",
			Check.name,
			Check.verdict
		);
	}

	let Storage = &Suites[3];

	Assert_Entries(Storage, &STORAGE, "VSCode::Storage");

	for Check in Storage.checks() {
		#[cfg(feature = "ReactorMementos")]
		assert!(
			Check.is_passed(),
			"storage gap entry {} did not observe a passing real oracle: {:?}",
			Check.name,
			Check.verdict
		);

		#[cfg(not(feature = "ReactorMementos"))]
		assert!(
			Check.is_unsupported(),
			"storage gap entry {} must be Unsupported without ReactorMementos: {:?}",
			Check.name,
			Check.verdict
		);
	}

	// Gap suites are diagnostics only: they never appear in the certifying set.
	let Suites = crate::IPC::ReactorConformance::VSCode::Suites();

	let Certifying:Vec<&str> =
		Suites.iter().map(|Suite| Suite.name.as_str()).collect();

	for Name in &Names {
		assert!(
			!Certifying.contains(Name),
			"gap suite {Name} must stay excluded from VSCode::Suites()"
		);
	}
}

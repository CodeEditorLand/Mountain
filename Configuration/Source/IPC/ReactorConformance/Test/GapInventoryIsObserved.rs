//! # LibraryMountain::IPC::ReactorConformance::Test::GapInventoryIsObserved: gap inventories observe real oracles
//!
//! ## Contract
//!
//! - `VSCode::GapSuites()` returns the four diagnostic suites in fixed order:
//!   `VSCode::FileSystemGaps`, `VSCode::ConfigurationGaps`,
//!   `VSCode::WorkspaceGaps` and `VSCode::StorageGaps`.
//! - The Filesystem gap inventory keeps its seven entries and endpoints and
//!   re-emits the real `VSCode::FileSystem` oracle checks, so every entry
//!   passes exactly when the corresponding URI parse/file check passes.
//! - The Configuration gap inventory keeps its three entries and endpoints and
//!   re-emits the real `VSCode::Configuration` oracle checks, so every entry
//!   passes exactly when the corresponding configuration helper check passes.
//! - The Workspace gap inventory keeps its two entries and endpoints and
//!   re-emits the real `VSCode::Workspace` oracle checks, so both entries pass
//!   exactly when the real checks pass.
//! - The Storage gap inventory keeps its three entries and endpoints and
//!   re-emits the real `VSCode::Storage` oracle checks: `Passed` when
//!   `ReactorMementos` is compiled, `Unsupported` (never a silent `Passed`)
//!   when the memento reactor feature is absent.
//! - Gap suites remain excluded from `VSCode::Suites()` and never certify.
//!
//! ## Limits
//!
//! - No gap inventory holds an assertion of its own any more; every entry is a
//!   delegation row. This test asserts the delegated verdicts so a regression
//!   in a real check is visible through the gap inventory as well.

use Reactor::Conformance::Suite;

/// Check names and endpoints of the Filesystem gap inventory, in fixed order.
const FILESYSTEM:[(&str, &str); 7] = [
	(
		"VSCode::FileSystem::URI.percentDecode/malformed-utf8-escape-preserved",

		"VSCode::FileSystem::URI.percentDecode",
	),

	(
		"VSCode::FileSystem::URI.parse/query-component",

		"VSCode::FileSystem::URI.parse",
	),

	(
		"VSCode::FileSystem::URI.parse/authority-without-slashes",

		"VSCode::FileSystem::URI.parse",
	),

	(
		"VSCode::FileSystem::URI.parse/fragment-in-file-uri",

		"VSCode::FileSystem::URI.parse",
	),

	(
		"VSCode::FileSystem::URI.file/relative-path-leading-slash",

		"VSCode::FileSystem::URI.file",
	),

	(
		"VSCode::FileSystem::URI.file/uppercase-drive-lowercased",

		"VSCode::FileSystem::URI.file",
	),

	(
		"VSCode::FileSystem::URI.file/path-is-not-parsed-as-uri",

		"VSCode::FileSystem::URI.file",
	),
];

/// Check names and endpoints of the Configuration gap inventory, in fixed order.
const CONFIGURATION:[(&str, &str); 3] = [
	(
		"VSCode::Configuration::NormalizeSettingsTree/null-intermediate-ignores-dotted-child",

		"VSCode::Configuration::NormalizeSettingsTree",
	),

	(
		"VSCode::Configuration::MergeValues/merge-without-overwrite",

		"VSCode::Configuration::MergeValues",
	),

	(
		"VSCode::Configuration::MergeChanges/mergeChanges/merge-change-sets",

		"VSCode::Configuration::MergeChanges",
	),
];

/// Check names and endpoints of the Workspace gap inventory, in fixed order.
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

/// Check names and endpoints of the Storage gap inventory, in fixed order.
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

/// Assert one delegated gap suite preserves its entries and endpoints.
fn Assert_Entries(Suite:&Suite, Expected:&[(&str, &str)], Family:&str) {

	assert_eq!(Suite.family, Family);

	assert_eq!(Suite.len(), Expected.len());

	for (Check, (Name, Endpoint)) in Suite.checks().iter().zip(Expected.iter()) {
		assert_eq!(Check.name, *Name);

		assert_eq!(Check.endpoint, *Endpoint);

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

	let FileSystem = &Suites[0];

	Assert_Entries(FileSystem, &FILESYSTEM, "VSCode::FileSystem");

	for Check in FileSystem.checks() {
		assert!(
			Check.is_passed(),

			"filesystem gap entry {} did not observe a passing real oracle: {:?}",

			Check.name,

			Check.verdict
		);
	}

	let Configuration = &Suites[1];

	Assert_Entries(Configuration, &CONFIGURATION, "VSCode::Configuration");

	for Check in Configuration.checks() {
		assert!(
			Check.is_passed(),

			"configuration gap entry {} did not observe a passing real oracle: {:?}",

			Check.name,

			Check.verdict
		);
	}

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

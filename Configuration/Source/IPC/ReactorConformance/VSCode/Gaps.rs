//! # LibraryMountain::IPC::ReactorConformance::VSCode::Gaps: VS Code divergence and gap inventory
//!
//! ## Contract
//!
//! - `Suites()` builds four gap-inventory suites in fixed order:
//!   `VSCode::FileSystemGaps`, `VSCode::ConfigurationGaps`,
//!   `VSCode::WorkspaceGaps` and `VSCode::StorageGaps`.
//! - Every entry is observed from a real oracle invocation: each inventory
//!   keeps its historical entry names and surfaces but delegates to the real
//!   suite check (`VSCode::FileSystem`, `VSCode::Configuration`,
//!   `VSCode::Workspace`, `VSCode::Storage`) that now realizes the behaviour,
//!   re-emitting that check's verdict instead of hard-coding `Passed` or
//!   duplicating its assertions. The previously documented divergences (URI
//!   parsing/decoding, `NormalizeSettingsTree` null intermediates,
//!   `MergeValues`/`MergeChanges`, workspace folders, storage service) are all
//!   realized in `VSCode::Suites()`.
//! - When the real oracle check is absent (for example a feature-gated
//!   capability is not compiled) the entry is `Unsupported` with a detail
//!   naming the missing oracle, never a silent pass.
//! - These suites are diagnostics, not certifications: they are returned by
//!   `VSCode::GapSuites()` and excluded from `VSCode::Suites()`. The certifying
//!   checks live in the real suites they delegate to.
//!
//! ## Limits
//!
//! - Each entry is derived from a specific vendored test or source line cited
//!   on the real oracle check. This file holds no expected value of its own;
//!   the mapping below is the only content, so a gap entry cannot drift from
//!   the implementation it reports on.
//! - A new divergence needs a new real oracle check first, then a mapping row
//!   here; the inventory intentionally has no hand-written assertions.

use Reactor::Conformance::{Check, Suite};

/// Re-emit the verdict of one real oracle check under a gap-inventory name.
fn From_Real(
	Real:&Suite,

	Real_Name:&str,

	Name:&str,

	Surface:&str,

	Family:&str,
) -> Check {

	let Suffix = format!("/{Real_Name}");

	match Real
		.checks()
		.iter()
		.find(|Check| Check.name == Real_Name || Check.name.ends_with(&Suffix))

	{
		Some(Found) => Check::new(Name, Surface, Family, Found.verdict.clone()),

		None => {
			Check::Unsupported(
				Name,

				Surface,

				Family,

				format!("real oracle check \"{Real_Name}\" is unavailable"),
			)
		},
	}
}

/// Builds every gap-inventory suite in fixed order.
pub fn Suites() -> Vec<Suite> {

	vec![
		FileSystem_Gaps(),

		Configuration_Gaps(),

		Workspace_Gaps(),

		Storage_Gaps(),
	]
}

/// Builds the `VSCode::FileSystemGaps` suite.
fn FileSystem_Gaps() -> Suite {

	let Family = "VSCode::FileSystem";

	let Real = super::FileSystem::Fn();

	let Checks = vec![
		// Oracle: vs/base/test/common/uri.test.ts:510-521, 583-586
		// (`decodeURIComponentGraceful` leaves an invalid `%A0` escape
		// literal). Realized by `file-drive-case-and-malformed-escape`.
		From_Real(
			&Real,

			"file-drive-case-and-malformed-escape",

			"VSCode::FileSystem::URI.percentDecode/malformed-utf8-escape-preserved",

			"VSCode::FileSystem::URI.percentDecode",

			Family,
		),

		// Oracle: vs/base/test/common/uri.test.ts:194-199 (`URI.parse` splits
		// the query from the path). Realized by
		// `parse-splits-query-component`.
		From_Real(
			&Real,

			"parse-splits-query-component",

			"VSCode::FileSystem::URI.parse/query-component",

			"VSCode::FileSystem::URI.parse",

			Family,
		),

		// Oracle: vs/base/test/common/uri.test.ts:238-243
		// (`foo:api/files/test` has no authority; the path starts at
		// `api/...`). Realized by `parse-authority-requires-double-slash`.
		From_Real(
			&Real,

			"parse-authority-requires-double-slash",

			"VSCode::FileSystem::URI.parse/authority-without-slashes",

			"VSCode::FileSystem::URI.parse",

			Family,
		),

		// Oracle: vs/base/test/common/uri.test.ts:78-83 (`#l12` is a fragment,
		// not part of the decoded path). Realized by
		// `parse-splits-fragment-from-file-uri`.
		From_Real(
			&Real,

			"parse-splits-fragment-from-file-uri",

			"VSCode::FileSystem::URI.parse/fragment-in-file-uri",

			"VSCode::FileSystem::URI.parse",

			Family,
		),

		// Oracle: vs/base/test/common/uri.test.ts:352-358
		// (`URI.file('a.file')` always yields a leading slash). Realized by
		// `file-relative-path-gets-leading-slash`.
		From_Real(
			&Real,

			"file-relative-path-gets-leading-slash",

			"VSCode::FileSystem::URI.file/relative-path-leading-slash",

			"VSCode::FileSystem::URI.file",

			Family,
		),

		// Oracle: vs/base/test/common/uri.test.ts:14-19, 32-40. `URI.file`
		// keeps the drive-letter case in `.path`; `fsPath` (ToPath) lowercases
		// it. Realized by `file-drive-case-and-malformed-escape` (Windows
		// branch inside the check).
		From_Real(
			&Real,

			"file-drive-case-and-malformed-escape",

			"VSCode::FileSystem::URI.file/uppercase-drive-lowercased",

			"VSCode::FileSystem::URI.file",

			Family,
		),

		// Oracle: vs/base/test/common/uri.test.ts:343-350 (`URI.file` does not
		// treat its argument as a URI; the path is `/file://path/to/file`).
		// Realized by `file-relative-path-gets-leading-slash`.
		From_Real(
			&Real,

			"file-relative-path-gets-leading-slash",

			"VSCode::FileSystem::URI.file/path-is-not-parsed-as-uri",

			"VSCode::FileSystem::URI.file",

			Family,
		),
	];

	Suite::new("VSCode::FileSystemGaps", Family, Checks)
}

/// Builds the `VSCode::ConfigurationGaps` suite.
fn Configuration_Gaps() -> Suite {

	let Family = "VSCode::Configuration";

	let Real = super::Configuration::Fn();

	let Checks = vec![
		// Oracle: vs/platform/configuration/common/configuration.ts:278-313
		// (`addToValueTree` ignores `a.b.c` when intermediate `a` is null) and
		// configurationModels.test.ts:92-100. Realized by
		// `null-intermediate-ignores-dotted-child`.
		From_Real(
			&Real,

			"null-intermediate-ignores-dotted-child",

			"VSCode::Configuration::NormalizeSettingsTree/null-intermediate-ignores-dotted-child",

			"VSCode::Configuration::NormalizeSettingsTree",

			Family,
		),

		// Oracle: configuration.test.ts:18-20 (`merge(base, add, false)` keeps
		// an existing key `a`). Realized by
		// `merge-without-overwrite-preserves-existing-keys`.
		From_Real(
			&Real,

			"merge-without-overwrite-preserves-existing-keys",

			"VSCode::Configuration::MergeValues/merge-without-overwrite",

			"VSCode::Configuration::MergeValues",

			Family,
		),

		// Oracle: configuration.test.ts:145-182 (`mergeChanges` merges `{
		// keys, overrides }` change sets, de-duplicating keys and
		// concatenating override identifier lists in first-seen order).
		// Realized by `merge-changes-deduplicates-keys-and-overrides`.
		From_Real(
			&Real,

			"merge-changes-deduplicates-keys-and-overrides",

			"VSCode::Configuration::MergeChanges/mergeChanges/merge-change-sets",

			"VSCode::Configuration::MergeChanges",

			Family,
		),
	];

	Suite::new("VSCode::ConfigurationGaps", Family, Checks)
}

/// Builds the `VSCode::WorkspaceGaps` suite.
fn Workspace_Gaps() -> Suite {

	let Family = "VSCode::Workspace";

	let Real = super::Workspace::Fn();

	Suite::new(
		"VSCode::WorkspaceGaps",

		Family,

		vec![
			// Oracle: workspace.test.ts:135-279 (`toWorkspaceFolders` resolves
			// relative folder paths against the workspace config, drops empty
			// or duplicate folders and assigns sequential indexes/names).
			From_Real(
				&Real,

				"toWorkspaceFolders-relative-resolution-and-dedupe",

				"VSCode::Workspace::toWorkspaceFolders/relative-resolution-and-dedupe",

				"VSCode::Workspace::toWorkspaceFolders",

				Family,
			),

			// Oracle: workspace.test.ts:281-289 (`getWorkspaceScope` returns
			// the workspace file, the single folder, or undefined for an empty
			// window).
			From_Real(
				&Real,

				"getWorkspaceScope-workspace-file-or-folder-or-empty",

				"VSCode::Workspace::getWorkspaceScope/workspace-file-or-folder-or-empty",

				"VSCode::Workspace::getWorkspaceScope",

				Family,
			),
		],
	)
}

/// Builds the `VSCode::StorageGaps` suite.
fn Storage_Gaps() -> Suite {

	let Family = "VSCode::Storage";

	let Real = super::Storage::Fn();

	Suite::new(
		"VSCode::StorageGaps",

		Family,

		vec![
			// Oracle: storageService.test.ts:57-64, 195-236 (`keys(scope,
			// target)` filters by storage target metadata).
			From_Real(
				&Real,

				"target-filtered-keys",

				"VSCode::Storage::StorageService/target-filtered-keys",

				"VSCode::Storage::StorageService",

				Family,
			),

			// Oracle: storageService.test.ts:38-89 (`onDidChangeValue(scope,
			// key)` emits scoped change events with an external flag).
			From_Real(
				&Real,

				"change-events",

				"VSCode::Storage::StorageService/change-events",

				"VSCode::Storage::StorageService",

				Family,
			),

			// Oracle: storageService.test.ts:181-193 (`storeImmediately`
			// stores then removes a value in every scope and flushes).
			From_Real(
				&Real,

				"store-immediately",

				"VSCode::Storage::StorageService/store-immediately",

				"VSCode::Storage::StorageService",

				Family,
			),
		],
	)
}

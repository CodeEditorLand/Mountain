//! # LibraryMountain::IPC::ReactorConformance::VSCode::Gaps: VS Code divergence and gap inventory
//!
//! ## Contract
//!
//! - `Suites()` builds four gap-inventory suites in fixed order:
//!   `VSCode::FileSystemGaps`, `VSCode::ConfigurationGaps`,
//!   `VSCode::WorkspaceGaps` and `VSCode::StorageGaps`.
//! - `Failed` records an implemented Mountain path that disagrees with the
//!   cited VS Code expected value; `Gap` records a documented missing
//!   capability with the VS Code expectation and Mountain's observed value or
//!   absent API in the detail.
//! - Every check is observed from a real oracle invocation. The Workspace and
//!   Storage gap inventories cover behaviours that are now realized in
//!   `VSCode::Workspace` and `VSCode::Storage`, so those entries delegate to
//!   the real suite's verdict for the same check instead of hard-coding
//!   `Passed`. When the real oracle check is absent (for example a
//!   feature-gated capability is not compiled) the entry is `Unsupported` with
//!   a detail naming the missing oracle, never a silent pass.
//! - These suites are diagnostics, not certifications: they are returned by
//!   `VSCode::GapSuites()` and excluded from `VSCode::Suites()`.
//!
//! ## Limits
//!
//! - Each entry is derived from a specific vendored test or source line cited
//!   in the check. They are not fixed here; fixing the implementation should
//!   turn the `Failed` entries into passing parity checks that can move into
//!   `VSCode::Suites()`.

use Reactor::Conformance::{Check, Suite};
use serde_json::{Map, Value, json};

use crate::Environment::Workspace::ConfigurationProvider::Loading::Merge::{
	MergeChanges,
	MergeValues,
	NormalizeSettingsTree,
};
use super::Check::{Fn as Verify, Windows_Only};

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

/// Converts a JSON object value into a `serde_json::Map` for the map-taking
/// helpers.
fn Object(Value_:Value) -> Map<String, Value> {
	match Value_ {
		Value::Object(Map) => Map,

		Other => panic!("expected a JSON object, got {Other}"),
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

	let Parse = "VSCode::FileSystem::URI.parse";

	let File = "VSCode::FileSystem::URI.file";

	let mut Checks:Vec<Check> = Vec::new();

	// Oracle: vs/base/test/common/uri.test.ts:510-521, 583-586 and
	// vs/base/common/uri.ts:746-764 (`decodeURIComponentGraceful` leaves an
	// invalid `%A0` escape literal; Mountain's percentDecode converts the
	// invalid UTF-8 byte to U+FFFD).
	Checks.push(Verify(
		"malformed-utf8-escape-preserved",
		"VSCode::FileSystem::URI.percentDecode",
		Family,
		|| {
			let Actual =
				crate::VSCode::base::common::uri::URI::percentDecode::Fn(
					"/some/%A0.txt",
				);

			assert_eq!(
				Actual, "/some/%A0.txt",
				"VS Code leaves invalid %A0 literal (uri.ts:746-757, uri.test.ts:583-586)"
			);
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:194-199 (`URI.parse` splits the
	// query from the path).
	Checks.push(Verify("query-component", Parse, Family, || {
		let Actual = crate::VSCode::base::common::uri::URI::parse::Fn(
			"http://api/files/test.me?t=1234",
		);

		assert_eq!(Actual["authority"], json!("api"));

		assert_eq!(Actual["path"], json!("/files/test.me"));

		assert_eq!(Actual["query"], json!("t=1234"));
	}));

	// Oracle: vs/base/test/common/uri.test.ts:238-243 (`foo:api/files/test`
	// has no authority; the path starts at `api/...`). Mountain splits the
	// first `/` into authority `api` and path `/files/test`.
	Checks.push(Verify(
		"authority-without-slashes",

		Parse,

		Family,

		|| {
			let Actual = crate::VSCode::base::common::uri::URI::parse::Fn(
				"foo:api/files/test",
			);

			assert_eq!(
				Actual["authority"],

				json!(""),

				"VS Code URI.parse('foo:api/files/test').authority is '' (uri.test.ts:238-243)"
			);

			assert_eq!(Actual["path"], json!("api/files/test"));
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:78-83 (`#l12` is a fragment, not
	// part of the decoded path).
	Checks.push(Verify("fragment-in-file-uri", Parse, Family, || {
		let Actual = crate::VSCode::base::common::uri::URI::parse::Fn(
			"file://shares/pröjects/c%23/#l12",
		);

		assert_eq!(Actual["authority"], json!("shares"));

		assert_eq!(Actual["path"], json!("/pröjects/c#/"));

		assert_eq!(Actual["fragment"], json!("l12"));
	}));

	// Oracle: vs/base/test/common/uri.test.ts:352-358 (`URI.file('a.file')`
	// always yields a leading slash).
	Checks.push(Verify("relative-path-leading-slash", File, Family, || {
		let Actual = crate::VSCode::base::common::uri::URI::file::Fn("a.file");

		assert_eq!(Actual["path"], json!("/a.file"));
	}));

	// Oracle: vs/base/test/common/uri.test.ts:14-19, 32-40. `URI.file` keeps
	// the drive-letter case in `.path`; `fsPath` (ToPath) lowercases it.
	Checks.push(Windows_Only(
		"uppercase-drive-lowercased",
		File,
		Family,
		|| {
			let Actual =
				crate::VSCode::base::common::uri::URI::file::Fn("C:/win/path");

			assert_eq!(Actual["path"], json!("/C:/win/path"));

			assert_eq!(
				crate::VSCode::base::common::uri::URI::file::ToPath::Fn(
					"/C:/win/path"
				),
				std::path::PathBuf::from("c:\\win\\path")
			);
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:343-350 (`URI.file` does not
	// treat its argument as a URI; the path is `/file://path/to/file`).
	Checks.push(Verify("path-is-not-parsed-as-uri", File, Family, || {
		let Actual = crate::VSCode::base::common::uri::URI::file::Fn(
			"file://path/to/file",
		);

		assert_eq!(Actual["path"], json!("/file://path/to/file"));
	}));

	Suite::new("VSCode::FileSystemGaps", Family, Checks)
}

/// Builds the `VSCode::ConfigurationGaps` suite.
fn Configuration_Gaps() -> Suite {
	let Family = "VSCode::Configuration";

	let Normalize = "VSCode::Configuration::NormalizeSettingsTree";

	let Merge = "VSCode::Configuration::MergeValues";

	let mut Checks:Vec<Check> = Vec::new();

	// Oracle: vs/platform/configuration/common/configuration.ts:278-313
	// (`addToValueTree` ignores `a.b.c` when intermediate `a` is null) and
	// configurationModels.test.ts:92-100 (`a` stays null, `a.b`/`a.b.c` are
	// undefined). Mountain's InsertDottedEntry replaces the null parent with an
	// object and nests the dotted child.
	Checks.push(Verify(
		"null-intermediate-ignores-dotted-child",

		Normalize,

		Family,

		|| {
			let Raw = Object(json!({
				"a": null,
				"a.b.c": { "c":1 }
			}));

			let Actual = Value::Object(NormalizeSettingsTree::Fn(&Raw));

			assert_eq!(
				Actual,

				json!({ "a":null }),

				"VS Code keeps a=null and ignores a.b.c (configurationModels.test.ts:92-100, configuration.ts:291-295)"
			);
		},
	));

	// Oracle: configuration.test.ts:18-20 (`merge(base, add, false)` keeps an
	// existing key `a`). `MergeValues::Fn_With(..., false)` now matches.
	Checks.push(Verify("merge-without-overwrite", Merge, Family, || {
		let mut Base = json!({ "a":1, "b":2 });

		MergeValues::Fn_With(&mut Base, json!({ "a":3, "c":4 }), false);

		assert_eq!(Base, json!({ "a":1, "b":2, "c":4 }));
	}));

	// Oracle: configuration.test.ts:145-182 (`mergeChanges` merges `{ keys,
	// overrides }` change sets, de-duplicating keys and concatenating override
	// identifier lists in first-seen order).
	Checks.push(Verify(
		"mergeChanges/merge-change-sets",
		"VSCode::Configuration::MergeChanges",
		Family,
		|| {
			let Actual = MergeChanges::Fn(&[
				json!({ "keys": ["a", "b"], "overrides": [] }),
				json!({ "keys": ["c", "d"], "overrides": [] }),
			]);

			assert_eq!(
				Actual,
				json!({ "keys": ["a", "b", "c", "d"], "overrides": [] })
			);
		},
	));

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

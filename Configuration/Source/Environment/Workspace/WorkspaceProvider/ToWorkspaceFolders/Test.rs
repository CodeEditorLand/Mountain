//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::ToWorkspaceFolders::Test: unit tests
//!
//! Oracle: `vs/platform/workspace/test/common/workspace.test.ts:135-279`
//! (`toWorkspaceFolders` resolves relative folder paths against the workspace
//! config, drops empty or duplicate folders and assigns sequential
//! indexes/names), using the same `extUriBiasedIgnorePathCase` policy.

use serde_json::{Value, json};

use url::Url;

use super::{Fn as ToWorkspaceFolders, Folder::ToWorkspaceFoldersFolder as ResolvedFolder};

fn URI(Text:&str) -> Url { Url::parse(Text).expect("test URI") }

fn Config() -> Url { URI("file:///src/test.code-workspace") }

fn Resolve(Configured:Value) -> Vec<ResolvedFolder> {

	ToWorkspaceFolders(
		Configured.as_array().expect("configured folders array"),

		&Config(),
	)
}

#[test]
fn SingleAbsoluteFolder() {

	let Actual = Resolve(json!([{ "path": "/src/test" }]));

	assert_eq!(Actual.len(), 1);

	assert_eq!(Actual[0].URI, URI("file:///src/test"));

	assert_eq!(Actual[0].RawPath.as_deref(), Some("/src/test"));

	assert_eq!(Actual[0].RawURI, None);

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "test");
}

#[test]
fn SingleRelativeFolder() {

	let Actual = Resolve(json!([{ "path": "./test" }]));

	assert_eq!(Actual.len(), 1);

	assert_eq!(Actual[0].URI, URI("file:///src/test"));

	assert_eq!(Actual[0].RawPath.as_deref(), Some("./test"));

	assert_eq!(Actual[0].RawURI, None);

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "test");
}

#[test]
fn SingleAbsoluteFolderWithName() {

	let Actual = Resolve(json!([{ "name": "hello", "path": "/src/test" }]));

	assert_eq!(Actual.len(), 1);

	assert_eq!(Actual[0].URI, URI("file:///src/test"));

	assert_eq!(Actual[0].RawPath.as_deref(), Some("/src/test"));

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "hello");
}

#[test]
fn MultipleUniqueAbsoluteFolders() {

	let Actual = Resolve(json!([
		{ "path": "/src/test2" },

		{ "path": "/src/test3" },

		{ "path": "/src/test1" }
	]));

	assert_eq!(Actual.len(), 3);

	assert_eq!(Actual[0].URI, URI("file:///src/test2"));

	assert_eq!(Actual[0].RawPath.as_deref(), Some("/src/test2"));

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "test2");

	assert_eq!(Actual[1].URI, URI("file:///src/test3"));

	assert_eq!(Actual[1].RawPath.as_deref(), Some("/src/test3"));

	assert_eq!(Actual[1].Index, 1);

	assert_eq!(Actual[1].Name, "test3");

	assert_eq!(Actual[2].URI, URI("file:///src/test1"));

	assert_eq!(Actual[2].RawPath.as_deref(), Some("/src/test1"));

	assert_eq!(Actual[2].Index, 2);

	assert_eq!(Actual[2].Name, "test1");
}

#[test]
fn MultipleUniqueAbsoluteFoldersWithNames() {

	let Actual = Resolve(json!([
		{ "path": "/src/test2" },

		{ "name": "noName", "path": "/src/test3" },

		{ "path": "/src/test1" }
	]));

	assert_eq!(Actual.len(), 3);

	assert_eq!(Actual[0].URI, URI("file:///src/test2"));

	assert_eq!(Actual[0].RawPath.as_deref(), Some("/src/test2"));

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "test2");

	assert_eq!(Actual[1].URI, URI("file:///src/test3"));

	assert_eq!(Actual[1].RawPath.as_deref(), Some("/src/test3"));

	assert_eq!(Actual[1].Index, 1);

	assert_eq!(Actual[1].Name, "noName");

	assert_eq!(Actual[2].URI, URI("file:///src/test1"));

	assert_eq!(Actual[2].RawPath.as_deref(), Some("/src/test1"));

	assert_eq!(Actual[2].Index, 2);

	assert_eq!(Actual[2].Name, "test1");
}

#[test]
fn MultipleUniqueAbsoluteAndRelativeFolders() {

	let Actual = Resolve(json!([
		{ "path": "/src/test2" },

		{ "name": "noName", "path": "/abc/test3" },

		{ "path": "./test1" }
	]));

	assert_eq!(Actual.len(), 3);

	assert_eq!(Actual[0].URI, URI("file:///src/test2"));

	assert_eq!(Actual[0].RawPath.as_deref(), Some("/src/test2"));

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "test2");

	assert_eq!(Actual[1].URI, URI("file:///abc/test3"));

	assert_eq!(Actual[1].RawPath.as_deref(), Some("/abc/test3"));

	assert_eq!(Actual[1].Index, 1);

	assert_eq!(Actual[1].Name, "noName");

	assert_eq!(Actual[2].URI, URI("file:///src/test1"));

	assert_eq!(Actual[2].RawPath.as_deref(), Some("./test1"));

	assert_eq!(Actual[2].Index, 2);

	assert_eq!(Actual[2].Name, "test1");
}

#[test]
fn MultipleAbsoluteFoldersWithDuplicates() {

	let Actual = Resolve(json!([
		{ "path": "/src/test2" },

		{ "name": "noName", "path": "/src/test2" },

		{ "path": "/src/test1" }
	]));

	assert_eq!(Actual.len(), 2);

	assert_eq!(Actual[0].URI, URI("file:///src/test2"));

	assert_eq!(Actual[0].RawPath.as_deref(), Some("/src/test2"));

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "test2");

	assert_eq!(Actual[1].URI, URI("file:///src/test1"));

	assert_eq!(Actual[1].RawPath.as_deref(), Some("/src/test1"));

	assert_eq!(Actual[1].Index, 1);

	assert_eq!(Actual[1].Name, "test1");
}

#[test]
fn MultipleAbsoluteAndRelativeFoldersWithDuplicates() {

	let Actual = Resolve(json!([
		{ "path": "/src/test2" },

		{ "name": "noName", "path": "/src/test3" },

		{ "path": "./test3" },

		{ "path": "/abc/test1" }
	]));

	assert_eq!(Actual.len(), 3);

	assert_eq!(Actual[0].URI, URI("file:///src/test2"));

	assert_eq!(Actual[0].RawPath.as_deref(), Some("/src/test2"));

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "test2");

	assert_eq!(Actual[1].URI, URI("file:///src/test3"));

	assert_eq!(Actual[1].RawPath.as_deref(), Some("/src/test3"));

	assert_eq!(Actual[1].Index, 1);

	assert_eq!(Actual[1].Name, "noName");

	assert_eq!(Actual[2].URI, URI("file:///abc/test1"));

	assert_eq!(Actual[2].RawPath.as_deref(), Some("/abc/test1"));

	assert_eq!(Actual[2].Index, 2);

	assert_eq!(Actual[2].Name, "test1");
}

#[test]
fn MultipleAbsoluteAndRelativeFoldersWithInvalidPaths() {

	let Actual = Resolve(json!([
		{ "path": "/src/test2" },

		{ "name": "noName", "path": "" },

		{ "path": "./test3" },

		{ "path": "/abc/test1" }
	]));

	assert_eq!(Actual.len(), 3);

	assert_eq!(Actual[0].URI, URI("file:///src/test2"));

	assert_eq!(Actual[0].RawPath.as_deref(), Some("/src/test2"));

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "test2");

	assert_eq!(Actual[1].URI, URI("file:///src/test3"));

	assert_eq!(Actual[1].RawPath.as_deref(), Some("./test3"));

	assert_eq!(Actual[1].Index, 1);

	assert_eq!(Actual[1].Name, "test3");

	assert_eq!(Actual[2].URI, URI("file:///abc/test1"));

	assert_eq!(Actual[2].RawPath.as_deref(), Some("/abc/test1"));

	assert_eq!(Actual[2].Index, 2);

	assert_eq!(Actual[2].Name, "test1");
}

#[test]
fn URIEntriesResolveAndKeepRawURI() {

	let Actual = Resolve(json!([
		{ "uri": "file:///src/test" },

		{ "name": "Remote", "uri": "file:///src/test2" }
	]));

	assert_eq!(Actual.len(), 2);

	assert_eq!(Actual[0].URI, URI("file:///src/test"));

	assert_eq!(Actual[0].RawURI.as_deref(), Some("file:///src/test"));

	assert_eq!(Actual[0].RawPath, None);

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "test");

	assert_eq!(Actual[1].URI, URI("file:///src/test2"));

	assert_eq!(Actual[1].RawURI.as_deref(), Some("file:///src/test2"));

	assert_eq!(Actual[1].Index, 1);

	assert_eq!(Actual[1].Name, "Remote");
}

#[test]
fn PathAndURIEntriesDeduplicate() {

	let Actual = Resolve(json!([
		{ "path": "/src/test" },

		{ "name": "Duplicate", "uri": "file:///src/test" }
	]));

	assert_eq!(Actual.len(), 1);

	assert_eq!(Actual[0].URI, URI("file:///src/test"));

	assert_eq!(Actual[0].RawPath.as_deref(), Some("/src/test"));

	assert_eq!(Actual[0].RawURI, None);

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "test");
}

#[test]
fn EmptyNameFallsBackToBasename() {

	let Actual = Resolve(json!([{ "name": "", "path": "/src/test" }]));

	assert_eq!(Actual.len(), 1);

	assert_eq!(Actual[0].Name, "test");
}

#[test]
fn MalformedEntriesAreDropped() {

	let Actual = Resolve(json!([
		null,

		"file:///src/test",

		{ "name": "OnlyName" },

		{ "path": 42 },

		{ "name": null, "path": "/src/test" },

		{ "name": 5, "path": "/src/test" },

		{ "uri": "not a url" },

		{ "uri": "http://[invalid" },

		{ "path": "", "uri": "file:///src/test" },

		{ "name": "Empty", "path": "" },

		{ "path": "/src/valid" }
	]));

	assert_eq!(
		Actual.len(),

		1,

		"expected only the valid entry, got {Actual:?}"
	);

	assert_eq!(Actual[0].URI, URI("file:///src/valid"));

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "valid");
}

#[test]
fn TrailingSlashesOnPathsAreNormalized() {

	let Actual = Resolve(json!([
		{ "path": "/src/test/" },

		{ "path": "./test" }
	]));

	assert_eq!(Actual.len(), 1);

	assert_eq!(Actual[0].URI, URI("file:///src/test"));

	assert_eq!(Actual[0].RawPath.as_deref(), Some("/src/test/"));

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "test");
}

#[test]
fn TrailingSlashOnURIEntryIsKeptAndDistinct() {

	let Actual = Resolve(json!([
		{ "uri": "file:///src/test/" },

		{ "path": "/src/test" }
	]));

	assert_eq!(Actual.len(), 2);

	assert_eq!(Actual[0].URI, URI("file:///src/test/"));

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "test");

	assert_eq!(Actual[1].URI, URI("file:///src/test"));

	assert_eq!(Actual[1].Index, 1);

	assert_eq!(Actual[1].Name, "test");
}

#[test]
fn ParentAndCurrentSegmentsResolveAgainstConfigFolder() {

	let Actual = Resolve(json!([
		{ "path": "../abc/test" },

		{ "path": "./sub/../test2" },

		{ "path": "test3" }
	]));

	assert_eq!(Actual.len(), 3);

	assert_eq!(Actual[0].URI, URI("file:///abc/test"));

	assert_eq!(Actual[0].Name, "test");

	assert_eq!(Actual[1].URI, URI("file:///src/test2"));

	assert_eq!(Actual[1].Name, "test2");

	assert_eq!(Actual[2].URI, URI("file:///src/test3"));

	assert_eq!(Actual[2].Name, "test3");
}

#[test]
fn WorkspaceConfigAtRootResolvesRelativeFolder() {

	let Actual = ToWorkspaceFolders(
		json!([{ "path": "./test" }])
			.as_array()
			.expect("configured folders array"),

		&URI("file:///test.code-workspace"),
	);

	assert_eq!(Actual.len(), 1);

	assert_eq!(Actual[0].URI, URI("file:///test"));

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "test");
}

#[test]
fn RemoteWorkspaceResolvesRelativePathsAndPreservesAuthority() {

	let Config =
		URI("vscode-remote://ssh-remote+host/home/user/test.code-workspace");

	let Actual = ToWorkspaceFolders(
		json!([
			{ "path": "./test" },

			{ "path": "/abs/path" },

			{ "uri": "vscode-remote://other-host/srv/test" }
		])
		.as_array()
		.expect("configured folders array"),

		&Config,
	);

	assert_eq!(Actual.len(), 3);

	assert_eq!(
		Actual[0].URI,

		URI("vscode-remote://ssh-remote+host/home/user/test")
	);

	assert_eq!(Actual[0].Name, "test");

	assert_eq!(Actual[1].URI, URI("vscode-remote://ssh-remote+host/abs/path"));

	assert_eq!(Actual[1].Name, "path");

	assert_eq!(Actual[2].URI, URI("vscode-remote://other-host/srv/test"));

	assert_eq!(Actual[2].Name, "test");
}

#[test]
fn NonFileURIsIgnorePathCaseForDuplicates() {

	let Config = URI("vscode-remote://authority/home/user/test.code-workspace");

	let Actual = ToWorkspaceFolders(
		json!([
			{ "path": "./Test" },

			{ "uri": "vscode-remote://authority/home/user/test" },

			{ "path": "/HOME/USER/TEST" }
		])
		.as_array()
		.expect("configured folders array"),

		&Config,
	);

	assert_eq!(Actual.len(), 1);

	assert_eq!(Actual[0].URI, URI("vscode-remote://authority/home/user/Test"));

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "Test");
}

#[test]
fn FileURIsIgnorePathCaseOnNonLinuxHosts() {

	let Actual = Resolve(json!([
		{ "path": "/src/Test" },

		{ "path": "/src/test" }
	]));

	if cfg!(target_os = "linux") {
		assert_eq!(Actual.len(), 2);
	} else {
		assert_eq!(Actual.len(), 1);

		assert_eq!(Actual[0].URI, URI("file:///src/Test"));

		assert_eq!(Actual[0].Name, "Test");
	}
}

#[test]
fn WindowsDriveFormConfigKeepsDriveForRootedPaths() {

	let Config = URI("file:///c:/src/test.code-workspace");

	let Actual = ToWorkspaceFolders(
		json!([
			{ "path": "/src/test" },

			{ "path": "./test2" },

			{ "path": "/abc/test3" },

			{ "path": "D:/other/folder" },

			{ "path": ".\\test4" }
		])
		.as_array()
		.expect("configured folders array"),

		&Config,
	);

	assert_eq!(Actual.len(), 5);

	assert_eq!(Actual[0].URI, URI("file:///c:/src/test"));

	assert_eq!(Actual[0].Index, 0);

	assert_eq!(Actual[0].Name, "test");

	assert_eq!(Actual[1].URI, URI("file:///c:/src/test2"));

	assert_eq!(Actual[1].Index, 1);

	assert_eq!(Actual[1].Name, "test2");

	assert_eq!(Actual[2].URI, URI("file:///c:/abc/test3"));

	assert_eq!(Actual[2].Index, 2);

	assert_eq!(Actual[2].Name, "test3");

	assert_eq!(Actual[3].URI, URI("file:///d:/other/folder"));

	assert_eq!(Actual[3].Index, 3);

	assert_eq!(Actual[3].Name, "folder");

	assert_eq!(Actual[4].URI, URI("file:///c:/src/test4"));

	assert_eq!(Actual[4].Index, 4);

	assert_eq!(Actual[4].Name, "test4");
}

#[test]
fn RelativeURIEntryIsMadeAbsolute() {

	let Actual = Resolve(json!([{ "uri": "foo:relative/path" }]));

	assert_eq!(Actual.len(), 1);

	assert_eq!(Actual[0].URI.scheme(), "foo");

	assert_eq!(Actual[0].URI.path(), "/relative/path");

	assert_eq!(Actual[0].Name, "path");

	assert_eq!(Actual[0].RawURI.as_deref(), Some("foo:relative/path"));
}

#[test]
fn EmptyBasenameFallsBackToAuthority() {

	let Actual = Resolve(json!([{ "uri": "foo://authority" }]));

	assert_eq!(Actual.len(), 1);

	assert_eq!(Actual[0].URI, URI("foo://authority/"));

	assert_eq!(Actual[0].Name, "authority");
}

#[test]
fn PercentEncodedFolderNameIsDecoded() {

	let Actual = Resolve(json!([{ "uri": "file:///src/my%20folder" }]));

	assert_eq!(Actual.len(), 1);

	assert_eq!(Actual[0].URI.path(), "/src/my%20folder");

	assert_eq!(Actual[0].Name, "my folder");
}

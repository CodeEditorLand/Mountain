//! # LibraryMountain::Binary::Initialize::CLIParse::Test: launch workspace resolution tests
//!
//! ## Contract
//!
//! - `Resolves_Workspace_File_Folders_And_Name`: an explicit `.code-workspace`
//!   file becomes workspace mode with its relative/absolute `path` and `uri`
//!   folders resolved, names preserved and the stem exposed as `WorkspaceName`.
//! - `Keeps_Single_Folder_Mode_For_Explicit_Directory`: an explicit directory
//!   still yields single-folder `Folders` with no workspace file.
//! - `Promotes_Workspace_File_Passed_As_Folder`: a `.code-workspace` path in
//!   the explicit folder list is promoted to workspace mode.
//! - `Recognises_Workspace_File_Only_For_Existing_Files`: the predicate rejects
//!   directories and other extensions.
//!
//! ## Limits
//!
//! - Uses a unique directory under the OS temp directory; removes it on
//!   completion. Does not mutate process environment variables.

use std::path::PathBuf;

use super::{Fn, IsWorkspaceFile};

fn UniqueRoot(Tag:&str) -> PathBuf {

	let Root = std::env::temp_dir().join(format!(
		"land-cli-parse-{}-{}",

		Tag,

		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("create test root");

	Root
}

fn WriteWorkspace(Root:&std::path::Path) -> PathBuf {

	for Name in ["public", "routes", "views"] {
		std::fs::create_dir_all(Root.join(Name)).expect("create folder");
	}

	let ConfigurationPath = Root.join("smoketest.code-workspace");

	let Document = serde_json::json!({
		"folders": [
			{ "path": "public" },
			{ "path": Root.join("routes").to_string_lossy() },
			{
				"name": "Custom",
				"uri": url::Url::from_directory_path(Root.join("views"))
					.expect("folder URI")
					.as_str()
			}
		],
		"settings": {
			"workbench.startupEditor": "none"
		}
	});

	std::fs::write(
		&ConfigurationPath,

		serde_json::to_string(&Document).expect("serialize workspace"),
	)
	.expect("write workspace");

	ConfigurationPath
}

#[test]
fn Resolves_Workspace_File_Folders_And_Name() {

	let Root = UniqueRoot("workspace");

	let ConfigurationPath = WriteWorkspace(&Root);

	let Outcome = Fn(Vec::new(), Some(ConfigurationPath.clone()));

	assert!(Outcome.Folders.is_empty());

	assert_eq!(
		Outcome
			.WorkspaceFile
			.as_deref()
			.and_then(|Path| Path.file_name())
			.and_then(|Name| Name.to_str()),

		Some("smoketest.code-workspace")
	);

	assert_eq!(Outcome.WorkspaceName.as_deref(), Some("smoketest"));

	assert_eq!(Outcome.WorkspaceFolders.len(), 3);

	assert_eq!(Outcome.WorkspaceFolders[0].Name, "public");

	assert_eq!(Outcome.WorkspaceFolders[0].URI.scheme(), "file");

	assert_eq!(Outcome.WorkspaceFolders[1].Name, "routes");

	assert_eq!(Outcome.WorkspaceFolders[2].Name, "Custom");

	assert_eq!(Outcome.WorkspaceFolders[2].Index, 2);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Keeps_Single_Folder_Mode_For_Explicit_Directory() {

	let Root = UniqueRoot("folder");

	let Project = Root.join("project");

	std::fs::create_dir_all(&Project).expect("create project");

	let Outcome = Fn(vec![Project.clone()], None);

	assert!(Outcome.WorkspaceFile.is_none());

	assert!(Outcome.WorkspaceFolders.is_empty());

	assert_eq!(Outcome.Folders.len(), 1);

	assert_eq!(
		Outcome.Folders[0].file_name().and_then(|Name| Name.to_str()),

		Some("project")
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Promotes_Workspace_File_Passed_As_Folder() {

	let Root = UniqueRoot("promote");

	let ConfigurationPath = WriteWorkspace(&Root);

	let Outcome = Fn(vec![ConfigurationPath], None);

	assert!(Outcome.Folders.is_empty());

	assert_eq!(Outcome.WorkspaceFolders.len(), 3);

	assert_eq!(Outcome.WorkspaceName.as_deref(), Some("smoketest"));

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Recognises_Workspace_File_Only_For_Existing_Files() {

	let Root = UniqueRoot("predicate");

	let ConfigurationPath = WriteWorkspace(&Root);

	assert!(IsWorkspaceFile::Fn(&ConfigurationPath));

	assert!(!IsWorkspaceFile::Fn(&Root));

	let Other = Root.join("settings.json");

	std::fs::write(&Other, "{}").expect("write other file");

	assert!(!IsWorkspaceFile::Fn(&Other));

	assert!(!IsWorkspaceFile::Fn(&Root.join("missing.code-workspace")));

	let _ = std::fs::remove_dir_all(&Root);
}

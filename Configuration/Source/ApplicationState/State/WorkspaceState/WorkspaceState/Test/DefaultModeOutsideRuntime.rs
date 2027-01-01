//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::Test::DefaultModeOutsideRuntime: DefaultModeOutsideRuntime

/// Default mode keeps its synchronous locked/atomic behavior outside a Tokio
/// runtime: `default()` spawns nothing and every reader and writer works
/// synchronously.
#[test]
fn Fn() {

	assert!(tokio::runtime::Handle::try_current().is_err());

	let State = WorkspaceState::default();

	assert!(!State.GetTrustStatus());

	assert_eq!(State.GetConfigurationPath(), None);

	assert_eq!(State.GetActiveDocumentURI(), None);

	assert!(State.GetWorkSpaceFolders().is_empty());

	State.SetTrustStatus(true);

	assert!(State.GetTrustStatus());

	let ConfigPath = std::path::PathBuf::from("/work/demo.code-workspace");

	State.SetConfigurationPath(Some(ConfigPath.clone()));

	assert_eq!(State.GetConfigurationPath(), Some(ConfigPath));

	State.SetActiveDocumentURI(Some(
		"file:///work/demo/src/main.rs".to_string(),
	));

	assert_eq!(
		State.GetActiveDocumentURI(),

		Some("file:///work/demo/src/main.rs".to_string())
	);

	let Seed = Folder("seed", 0);

	State.SetWorkSpaceFolders(vec![Seed.clone()]);

	assert_eq!(State.GetWorkSpaceFolders(), vec![Seed.clone()]);

	let Next = Folder("next", 0);

	let (Added, Removed) =
		State.SetWorkSpaceFoldersReturnDelta(vec![Next.clone()]);

	assert_eq!(Added, vec![Next.clone()]);

	assert_eq!(Removed, vec![Seed]);

	let Transition = State.SetWindowFocused(false);

	assert!(!Transition.State.IsFocused);

	assert!(!Transition.State.IsActive);

	assert!(Transition.FocusedChanged);

	assert!(Transition.ActiveChanged);
}

use url::Url;

use crate::ApplicationState::{
	DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow as WorkspaceState,
};

fn Folder(Name:&str, Index:usize) -> WorkSpaceFolderStateDTO {

	WorkSpaceFolderStateDTO::New(
		Url::parse(&format!("file:///work/{Name}")).expect("folder URI"),

		Name.to_string(),

		Index,
	)
	.expect("folder DTO")
}

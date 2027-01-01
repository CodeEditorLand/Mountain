//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::Test::FoldersAndDeltaParity: FoldersAndDeltaParity

#[test]
fn Fn() {

	let State = WorkspaceState::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let A = Folder("a", 0);

		let B = Folder("b", 1);

		let C = Folder("c", 2);

		// Initial replacement from empty adds everything and removes nothing.
		let (Added, Removed) = State
			.SetWorkSpaceFoldersReturnDelta(vec![A.clone(), B.clone()])
			.await;

		assert_eq!(Added, vec![A.clone(), B.clone()]);

		assert!(Removed.is_empty());

		assert_eq!(State.GetWorkSpaceFolders(), vec![A.clone(), B.clone()]);

		// Replace [A, B] with [B, C]: B is unchanged by URI even though its
		// index changes; only C is added and only A is removed.
		let BReindexed = Folder("b", 0);

		let CReindexed = Folder("c", 1);

		let (Added, Removed) = State
			.SetWorkSpaceFoldersReturnDelta(vec![
				BReindexed.clone(),

				CReindexed.clone(),
			])
			.await;

		assert_eq!(Added, vec![CReindexed.clone()]);

		assert_eq!(Removed, vec![A.clone()]);

		assert_eq!(
			State.GetWorkSpaceFolders(),

			vec![BReindexed.clone(), CReindexed.clone()]
		);

		// Renaming and re-indexing the same URI set produces an empty delta:
		// comparison is by URI, not by name or index.
		let BRenamed = WorkSpaceFolderStateDTO::New(
			Url::parse("file:///work/b").expect("folder URI"),

			"renamed".to_string(),

			0,
		)
		.expect("folder DTO");

		let (Added, Removed) = State
			.SetWorkSpaceFoldersReturnDelta(vec![BRenamed, Folder("c", 1)])
			.await;

		assert!(Added.is_empty());

		assert!(Removed.is_empty());

		assert_eq!(State.GetWorkSpaceFolders()[0].Name, "renamed");

		// Plain replacement writes the list without exposing a delta.
		State.SetWorkSpaceFolders(vec![A.clone()]).await;

		assert_eq!(State.GetWorkSpaceFolders(), vec![A.clone()]);

		// Replacing with the empty list removes every previous folder.
		let (Added, Removed) =
			State.SetWorkSpaceFoldersReturnDelta(Vec::new()).await;

		assert!(Added.is_empty());

		assert_eq!(Removed, vec![A.clone()]);

		assert!(State.GetWorkSpaceFolders().is_empty());
	});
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

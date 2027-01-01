//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Test::CustomDocumentAndStatusBarOperations: CustomDocumentAndStatusBarOperations

#[test]
fn Fn() {
	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = MarkerState::default();

		let Document = |ViewType: &str| {
			CustomDocumentStateDTO {
				URI: Url::parse("file:///note.md").expect("url"),
				ViewType: ViewType.to_string(),
				SideCarIdentifier: "cocoa".to_string(),
				IsEditable: true,
				BackupIdentifier: None,
				Edits: BBTreeMap::new(),
			}
		};

		let StatusItem = |Text: &str| {
			StatusBarDTO {
				EntryIdentifier: "entry".to_string(),
				ItemIdentifier: "item".to_string(),
				ExtensionIdentifier: "ext".to_string(),
				Name: None,
				Text: Text.to_string(),
				Tooltip: None,
				HasTooltipProvider: false,
				Command: None,
				Color: None,
				BackgroundColor: None,
				IsAlignedLeft: false,
				Priority: None,
				AccessibilityInformation: None,
			}
		};

		State
			.AddOrUpdateCustomDocument("alpha".to_string(), Document("one"))
			.await;

		State
			.AddOrUpdateCustomDocument("beta".to_string(), Document("two"))
			.await;

		let Documents = State.GetCustomDocuments();

		assert_eq!(Documents.len(), 2);

		assert_eq!(
			Documents.get("alpha").map(|Document| Document.ViewType.as_str()),
			Some("one")
		);

		assert_eq!(
			Documents.get("beta").map(|Document| Document.ViewType.as_str()),
			Some("two")
		);

		// Upsert replaces the document under the same key.
		State
			.AddOrUpdateCustomDocument("alpha".to_string(), Document("updated"))
			.await;

		assert_eq!(
			State
				.GetCustomDocuments()
				.get("alpha")
				.map(|Document| Document.ViewType.clone()),
			Some("updated".to_string())
		);

		State.RemoveCustomDocument("alpha").await;

		assert!(!State.GetCustomDocuments().contains_key("alpha"));

		assert_eq!(State.GetCustomDocuments().len(), 1);

		// Removing an absent id is a no-op.
		State.RemoveCustomDocument("missing").await;

		assert_eq!(State.GetCustomDocuments().len(), 1);

		State
			.AddOrUpdateStatusBarItem("left".to_string(), StatusItem("hello"))
			.await;

		State
			.AddOrUpdateStatusBarItem("right".to_string(), StatusItem("world"))
			.await;

		let Items = State.GetStatusBarItems();

		assert_eq!(Items.len(), 2);

		assert_eq!(
			Items.get("left").map(|Item| Item.Text.as_str()),
			Some("hello")
		);

		State
			.AddOrUpdateStatusBarItem("left".to_string(), StatusItem("updated"))
			.await;

		assert_eq!(
			State.GetStatusBarItems().get("left").map(|Item| Item.Text.clone()),
			Some("updated".to_string())
		);

		State.RemoveStatusBarItem("right").await;

		assert!(!State.GetStatusBarItems().contains_key("right"));

		assert_eq!(State.GetStatusBarItems().len(), 1);

		State.RemoveStatusBarItem("missing").await;

		assert_eq!(State.GetStatusBarItems().len(), 1);
	});
}

use url::Url;
use Common::StatusBar::DTO::StatusBarDTORow as StatusBarDTO;
use bbtree::unsync::BBTreeMap;

use crate::ApplicationState::{
	DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	State::FeatureState::Diagnostics::Markers::DiagnosticsMarkers as MarkerState,
};

//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Test::ConcurrentUpdatesSurvive: ConcurrentUpdatesSurvive

#[test]
fn Fn() {
	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// All writers race the very first write, so they race the lazy actor
		// start as well as each other's writes.
		let State = MarkerState::default();

		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				State
					.AddOrUpdateCustomDocument(
						format!("doc{Index}"),
						CustomDocumentStateDTO {
							URI: Url::parse(&format!("file:///doc{Index}.md"))
								.expect("url"),
							ViewType: format!("view{Index}"),
							SideCarIdentifier: "cocoa".to_string(),
							IsEditable: true,
							BackupIdentifier: None,
							Edits: BBTreeMap::new(),
						},
					)
					.await;

				State
					.AddOrUpdateStatusBarItem(
						format!("bar{Index}"),
						StatusBarDTO {
							EntryIdentifier: format!("bar{Index}"),
							ItemIdentifier: format!("item{Index}"),
							ExtensionIdentifier: "ext".to_string(),
							Name: None,
							Text: format!("text{Index}"),
							Tooltip: None,
							HasTooltipProvider: false,
							Command: None,
							Color: None,
							BackgroundColor: None,
							IsAlignedLeft: false,
							Priority: None,
							AccessibilityInformation: None,
						},
					)
					.await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		assert_eq!(
			State.GetCustomDocuments().len(),
			32,
			"every concurrent custom document must survive"
		);

		assert_eq!(
			State.GetStatusBarItems().len(),
			32,
			"every concurrent status bar item must survive"
		);

		for Index in 0..32 {
			assert_eq!(
				State
					.GetCustomDocuments()
					.get(&format!("doc{Index}"))
					.map(|Document| Document.ViewType.clone()),
				Some(format!("view{Index}"))
			);

			assert_eq!(
				State
					.GetStatusBarItems()
					.get(&format!("bar{Index}"))
					.map(|Item| Item.Text.clone()),
				Some(format!("text{Index}"))
			);
		}
	});
}

use url::Url;
use Common::StatusBar::DTO::StatusBarDTORow as StatusBarDTO;
use bbtree::unsync::BBTreeMap;

use crate::ApplicationState::{
	DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	State::FeatureState::Diagnostics::Markers::DiagnosticsMarkers as MarkerState,
};

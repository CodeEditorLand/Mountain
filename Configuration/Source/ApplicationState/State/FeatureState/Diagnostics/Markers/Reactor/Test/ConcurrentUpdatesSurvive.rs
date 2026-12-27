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
							URI:Url::parse(&format!("file:///doc{Index}.md"))
								.expect("url"),
							ViewType:format!("view{Index}"),
							SideCarIdentifier:"cocoa".to_string(),
							IsEditable:true,
							BackupIdentifier:None,
							Edits:HashMap::new(),
						},
					)
					.await;

				State
					.AddOrUpdateStatusBarItem(
						format!("bar{Index}"),
						StatusBarDTO {
							EntryIdentifier:format!("bar{Index}"),
							ItemIdentifier:format!("item{Index}"),
							ExtensionIdentifier:"ext".to_string(),
							Name:None,
							Text:format!("text{Index}"),
							Tooltip:None,
							HasTooltipProvider:false,
							Command:None,
							Color:None,
							BackgroundColor:None,
							IsAlignedLeft:false,
							Priority:None,
							AccessibilityInformation:None,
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

		// Concurrent handle allocation yields every value exactly once.
		let mut Handles = Vec::new();

		for _ in 0..32 {
			let State = State.clone();

			Handles.push(tokio::spawn(async move {
				State.GetNextSourceControlManagementProviderHandle().await
			}));
		}

		let mut Allocated = Vec::new();

		for Task in Handles {
			Allocated.push(Task.await.expect("handle task"));
		}

		Allocated.sort_unstable();

		assert_eq!(Allocated, (1..=32).collect::<Vec<u32>>());

		// Concurrent provider inserts and group resource writes must all land.
		let mut Providers = Vec::new();

		for Index in 0..32u32 {
			let State = State.clone();

			Providers.push(tokio::spawn(async move {
				State
					.Handle
					.InsertProvider(
						u64::from(Index),
						Provider::Struct {
							Handle:Index,
							IconPath:None,
							Identifier:"git".to_string(),
							InputBoxDocumentURI:None,
							Label:format!("Provider {Index}"),
							ParentHandle:None,
							RootURI:None,
							Count:None,
							CommitTemplate:None,
							AcceptInputCommand:None,
							InputBox:None,
						},
					)
					.await;

				State
					.Handle
					.SetGroupResources(100, format!("group{Index}"), vec![])
					.await;
			}));
		}

		for Task in Providers {
			Task.await.expect("provider task");
		}

		assert_eq!(
			State.Handle.Providers(|Providers| Providers.len()),
			32,
			"every concurrent provider must survive"
		);

		assert_eq!(
			State.Handle.ReadResourceMap(100, |Resources| Resources.len()),
			Some(32),
			"every concurrent group resource row must survive"
		);
	});
}

use std::collections::HashMap;

use url::Url;
use Common::{
	SourceControlManagement::DTO::Provider,
	StatusBar::DTO::Struct as StatusBarDTO,
};

use crate::ApplicationState::{
	DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	State::FeatureState::Diagnostics::Markers::Struct as MarkerState,
};

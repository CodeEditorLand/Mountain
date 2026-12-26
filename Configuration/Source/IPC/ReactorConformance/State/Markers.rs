//! # LibraryMountain::IPC::ReactorConformance::State::Markers: markers reactor checks
//!
//! ## Contract
//!
//! - With `ReactorDiagnostics`, exercises custom documents, status-bar items
//!   and the SCM provider-handle counter through the real `MarkerState` handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.
//! - SCM provider/group/resource operations are covered by the existing reactor
//!   tests and are not duplicated here.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `Markers` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorDiagnostics")]
	{
		use std::collections::HashMap;

		use url::Url;

		use Common::StatusBar::DTO::Struct as StatusBarDTO;

		use crate::{
			ApplicationState::{
				DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
				State::FeatureState::Diagnostics::Markers::Struct as MarkerState,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "Markers";

		let AddDocument = "Markers::AddOrUpdateCustomDocument";

		let RemoveDocument = "Markers::RemoveCustomDocument";

		let AddStatusItem = "Markers::AddOrUpdateStatusBarItem";

		let RemoveStatusItem = "Markers::RemoveStatusBarItem";

		let NextProviderHandle =
			"Markers::GetNextSourceControlManagementProviderHandle";

		let ReadMarkers = "Markers::GetCustomDocuments";

		let Document = |ViewType:&str| {
			CustomDocumentStateDTO {
				URI:Url::parse("file:///note.md").expect("url"),

				ViewType:ViewType.to_string(),

				SideCarIdentifier:"cocoa".to_string(),

				IsEditable:true,

				BackupIdentifier:None,

				Edits:HashMap::new(),
			}
		};

		let StatusItem = |Text:&str| {
			StatusBarDTO {
				EntryIdentifier:"entry".to_string(),

				ItemIdentifier:"item".to_string(),

				ExtensionIdentifier:"ext".to_string(),

				Name:None,

				Text:Text.to_string(),

				Tooltip:None,

				HasTooltipProvider:false,

				Command:None,

				Color:None,

				BackgroundColor:None,

				IsAlignedLeft:false,

				Priority:None,

				AccessibilityInformation:None,
			}
		};

		Suite::new(
			"State::Markers",

			Family,

			vec![
				Verify(
					"custom-document-add-and-upsert",

					AddDocument,

					Family,

					|| {
						let State = MarkerState::default();

						Run(async {
							assert!(State.GetCustomDocuments().is_empty());

							State
								.AddOrUpdateCustomDocument(
									"alpha".to_string(),

									Document("one"),
								)
								.await;

							State
								.AddOrUpdateCustomDocument(
									"beta".to_string(),

									Document("two"),
								)
								.await;

							let Documents = State.GetCustomDocuments();

							assert_eq!(Documents.len(), 2);

							assert_eq!(
								Documents
									.get("alpha")
									.map(|Document| Document.ViewType.as_str()),

								Some("one")
							);

							assert_eq!(
								Documents
									.get("beta")
									.map(|Document| Document.ViewType.as_str()),

								Some("two")
							);

							State
								.AddOrUpdateCustomDocument(
									"alpha".to_string(),

									Document("updated"),
								)
								.await;

							assert_eq!(
								State
									.GetCustomDocuments()
									.get("alpha")
									.map(|Document| Document.ViewType.clone()),

								Some("updated".to_string())
							);

							assert_eq!(State.GetCustomDocuments().len(), 2);
						});
					},
				),

				Verify(
					"custom-document-removal",

					RemoveDocument,

					Family,

					|| {
						let State = MarkerState::default();

						Run(async {
							State
								.AddOrUpdateCustomDocument(
									"alpha".to_string(),

									Document("one"),
								)
								.await;

							State
								.AddOrUpdateCustomDocument(
									"beta".to_string(),

									Document("two"),
								)
								.await;

							State.RemoveCustomDocument("alpha").await;

							assert!(
								!State
									.GetCustomDocuments()
									.contains_key("alpha")
							);

							assert_eq!(State.GetCustomDocuments().len(), 1);

							State.RemoveCustomDocument("missing").await;

							assert_eq!(State.GetCustomDocuments().len(), 1);
						});
					},
				),

				Verify(
					"status-item-add-and-upsert",

					AddStatusItem,

					Family,

					|| {
						let State = MarkerState::default();

						Run(async {
							assert!(State.GetStatusBarItems().is_empty());

							State
								.AddOrUpdateStatusBarItem(
									"left".to_string(),

									StatusItem("hello"),
								)
								.await;

							State
								.AddOrUpdateStatusBarItem(
									"right".to_string(),

									StatusItem("world"),
								)
								.await;

							let Items = State.GetStatusBarItems();

							assert_eq!(Items.len(), 2);

							assert_eq!(
								Items
									.get("left")
									.map(|Item| Item.Text.as_str()),

								Some("hello")
							);

							State
								.AddOrUpdateStatusBarItem(
									"left".to_string(),

									StatusItem("updated"),
								)
								.await;

							assert_eq!(
								State
									.GetStatusBarItems()
									.get("left")
									.map(|Item| Item.Text.clone()),

								Some("updated".to_string())
							);

							assert_eq!(State.GetStatusBarItems().len(), 2);
						});
					},
				),

				Verify("status-item-removal", RemoveStatusItem, Family, || {
					let State = MarkerState::default();

					Run(async {
						State
							.AddOrUpdateStatusBarItem(
								"left".to_string(),

								StatusItem("hello"),
							)
							.await;

						State
							.AddOrUpdateStatusBarItem(
								"right".to_string(),

								StatusItem("world"),
							)
							.await;

						State.RemoveStatusBarItem("right").await;

						assert!(
							!State.GetStatusBarItems().contains_key("right")
						);

						assert_eq!(State.GetStatusBarItems().len(), 1);

						State.RemoveStatusBarItem("missing").await;

						assert_eq!(State.GetStatusBarItems().len(), 1);
					});
				}),

				Verify(
					"provider-handle-starts-at-one",

					NextProviderHandle,

					Family,

					|| {
						let State = MarkerState::default();

						Run(async {
							assert_eq!(
								State
									.GetNextSourceControlManagementProviderHandle(
									)
									.await,

								1
							);

							assert_eq!(
								State
									.GetNextSourceControlManagementProviderHandle(
									)
									.await,

								2
							);

							assert_eq!(
								State
									.GetNextSourceControlManagementProviderHandle(
									)
									.await,

								3
							);

							assert_eq!(
								State.Handle.Read(|Snapshot| {
									Snapshot.NextSourceControlManagementProviderHandle
								}),

								4
							);

							assert_eq!(State.Handle.ActiveProvider(), 0);
						});
					},
				),

				Verify(
					"documents-and-status-items-are-independent",

					ReadMarkers,

					Family,

					|| {
						let State = MarkerState::default();

						Run(async {
							State
								.AddOrUpdateCustomDocument(
									"alpha".to_string(),

									Document("one"),
								)
								.await;

							assert_eq!(State.GetCustomDocuments().len(), 1);

							assert!(State.GetStatusBarItems().is_empty());

							State
								.AddOrUpdateStatusBarItem(
									"left".to_string(),

									StatusItem("hello"),
								)
								.await;

							assert_eq!(State.GetStatusBarItems().len(), 1);

							assert_eq!(State.GetCustomDocuments().len(), 1);
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorDiagnostics"))]
	{
		Unsupported("State::Markers", "Markers", "ReactorDiagnostics")
	}
}

//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Test::SCMProviderGroupResourceOperations: SCMProviderGroupResourceOperations

#[test]
fn Fn() {
	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = MarkerState::default();

		let MakeProvider = |Handle:u32, Label:&str| {
			Provider::Struct {
				Handle,
				IconPath:None,
				Identifier:"git".to_string(),
				InputBoxDocumentURI:None,
				Label:Label.to_string(),
				ParentHandle:None,
				RootURI:None,
				Count:None,
				CommitTemplate:None,
				AcceptInputCommand:None,
				InputBox:None,
			}
		};

		let MakeResource = |ProviderHandle:u32, GroupID:&str, URI:&str| {
			Resource::Struct {
				ProviderHandle,
				GroupIdentifier:GroupID.to_string(),
				ResourceURI:serde_json::json!({ "external": URI }),
				Decorations:serde_json::json!({}),
			}
		};

		State.Handle.InsertProvider(7, MakeProvider(7, "Git")).await;

		State.Handle.InsertGroups(7, HashMap::new()).await;

		assert_eq!(
			State.Handle.ReadProvider(7, |Provider| Provider.Label.clone()),
			Some("Git".to_string())
		);

		// Unknown provider reads yield `None`.
		assert_eq!(
			State.Handle.ReadProvider(99, |Provider| Provider.Handle),
			None
		);

		// Upsert creates the group under an existing provider.
		let Created = State
			.Handle
			.UpsertGroup(7, "changes".to_string(), "Changes".to_string())
			.await
			.expect("group created");

		assert_eq!(Created.Identifier, "changes");

		assert_eq!(Created.Label, "Changes");

		assert_eq!(Created.ProviderHandle, 7);

		// Upsert updates the label of an existing group.
		let Updated = State
			.Handle
			.UpsertGroup(7, "changes".to_string(), "Changed".to_string())
			.await
			.expect("group updated");

		assert_eq!(Updated.Label, "Changed");

		assert_eq!(
			State
				.Handle
				.ReadGroupMap(7, |Groups| Groups.len())
				.unwrap_or_default(),
			1
		);

		// Unknown provider handles are ignored by group upsert.
		assert!(
			State
				.Handle
				.UpsertGroup(99, "changes".to_string(), "Changes".to_string())
				.await
				.is_none()
		);

		State
			.Handle
			.SetGroupResources(
				7,
				"changes".to_string(),
				vec![MakeResource(7, "changes", "file:///a.rs")],
			)
			.await;

		assert_eq!(
			State.Handle.ReadResourceMap(7, |Resources| {
				Resources.get("changes").map(|Resources| Resources.len())
			}),
			Some(Some(1))
		);

		// A missing provider resource map is created on demand.
		State.Handle.SetGroupResources(8, "staged".to_string(), vec![]).await;

		assert_eq!(
			State.Handle.ReadResourceMap(8, |Resources| {
				Resources.contains_key("staged")
			}),
			Some(true)
		);

		// UpdateProvider replaces the provider and returns the stored value.
		let UpdatedProvider = State
			.Handle
			.UpdateProvider(7, |Provider| {
				Provider.Count = Some(3);

				Provider.Label = "Git Updated".to_string();
			})
			.await
			.expect("provider updated");

		assert_eq!(UpdatedProvider.Count, Some(3));

		assert_eq!(UpdatedProvider.Label, "Git Updated");

		assert_eq!(
			State.Handle.ReadProvider(7, |Provider| Provider.Count),
			Some(Some(3))
		);

		// Updating an absent provider does not create one.
		assert!(
			State
				.Handle
				.UpdateProvider(99, |Provider| {
					Provider.Label = "ghost".to_string();
				})
				.await
				.is_none()
		);

		assert_eq!(
			State.Handle.ReadProvider(99, |Provider| Provider.Handle),
			None
		);

		State.Handle.SetActiveProvider(7).await;

		assert_eq!(State.Handle.ActiveProvider(), 7);

		State.Handle.SetActiveProvider(0).await;

		assert_eq!(State.Handle.ActiveProvider(), 0);

		// Only provider 7 was registered; the on-demand resource map for 8
		// does not create a provider entry.
		assert_eq!(State.Handle.Providers(|Providers| Providers.len()), 1);

		assert_eq!(State.Handle.Groups(|Groups| Groups.len()), 1);

		assert_eq!(State.Handle.Resources(|Resources| Resources.len()), 2);

		State.Handle.RemoveProvider(7).await;

		State.Handle.RemoveGroups(7).await;

		assert_eq!(
			State.Handle.ReadProvider(7, |Provider| Provider.Handle),
			None
		);

		assert_eq!(State.Handle.ReadGroupMap(7, |Groups| Groups.len()), None);

		// Resources are removed by their own explicit map only.
		assert_eq!(
			State.Handle.ReadResourceMap(7, |Resources| {
				Resources.contains_key("changes")
			}),
			Some(true)
		);
	});
}

use std::collections::HashMap;

use Common::SourceControlManagement::DTO::{Provider, Resource};

use crate::ApplicationState::State::FeatureState::Diagnostics::Markers::Struct as MarkerState;

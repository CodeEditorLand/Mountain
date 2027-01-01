//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor::Test::OwnerAndResourceScopingParity: OwnerAndResourceScopingParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = DiagnosticsState::default();

		let Marker = |Message:&str| {
			MarkerDataDTO {
				Severity:4,
				Message:Message.to_string(),
				..Default::default()
			}
		};

		let OwnerA = BBTreeMap::from([
			("file:///shared.rs".to_string(), vec![Marker("a-shared")]),

			("file:///a.rs".to_string(), vec![Marker("a-only")]),
		]);

		let OwnerB = BBTreeMap::from([(
			"file:///shared.rs".to_string(),

			vec![Marker("b-shared")],
		)]);

		State.SetByOwner("owner-a".to_string(), OwnerA).await;

		State.SetByOwner("owner-b".to_string(), OwnerB).await;

		assert_eq!(
			State.GetByOwnerAndResource("owner-a", "file:///shared.rs")[0]
				.Message,

			"a-shared"
		);

		assert_eq!(
			State.GetByOwnerAndResource("owner-b", "file:///shared.rs")[0]
				.Message,

			"b-shared"
		);

		assert_eq!(State.GetByOwner("owner-a").len(), 2);

		assert_eq!(State.GetByOwner("owner-b").len(), 1);

		// Clearing owner B's shared resource leaves owner A's entry intact.
		State.ClearByOwnerAndResource("owner-b", "file:///shared.rs").await;

		assert!(State.GetByOwner("owner-b").is_empty());

		assert_eq!(State.GetByOwner("owner-a").len(), 2);

		// Clearing owner A's shared resource leaves owner B's empty owner map.
		State.ClearByOwnerAndResource("owner-a", "file:///shared.rs").await;

		assert_eq!(
			State.GetByOwnerAndResource("owner-a", "file:///a.rs")[0].Message,

			"a-only"
		);

		assert!(State.GetByOwner("owner-b").is_empty());

		// Replacing an owner's map drops resources absent from the new map.
		State
			.SetByOwner(
				"owner-a".to_string(),

				BBTreeMap::from([(
					"file:///fresh.rs".to_string(),

					vec![Marker("fresh")],
				)]),
			)
			.await;

		assert!(
			State.GetByOwnerAndResource("owner-a", "file:///a.rs").is_empty()
		);

		assert_eq!(
			State.GetByOwnerAndResource("owner-a", "file:///fresh.rs")[0]
				.Message,

			"fresh"
		);

		// Inserting an empty owner map keeps the owner key.
		State.SetByOwner("empty".to_string(), BBTreeMap::new()).await;

		assert!(State.GetByOwner("empty").is_empty());

		assert!(State.GetAll().contains_key("empty"));

		// Missing owners/resources yield empty values, not `None`.
		assert!(State.GetByOwner("missing").is_empty());

		assert!(
			State.GetByOwnerAndResource("missing", "file:///none").is_empty()
		);

		assert!(
			State.GetByOwnerAndResource("owner-a", "file:///none").is_empty()
		);

		// Handle-level clears report whether an entry was removed.
		assert!(
			!State
				.DiagnosticsMap
				.ClearByOwnerAndResource("missing", "file:///none")
				.await
		);

		assert!(
			State
				.DiagnosticsMap
				.ClearByOwnerAndResource("owner-a", "file:///fresh.rs")
				.await
		);
	});
}


use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use crate::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::DiagnosticsDiagnostics as DiagnosticsState;

use bbtree::unsync::BBTreeMap;

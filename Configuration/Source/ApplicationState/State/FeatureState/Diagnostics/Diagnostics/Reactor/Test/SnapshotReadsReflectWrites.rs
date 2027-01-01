//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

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
				Severity:8,
				Message:Message.to_string(),
				..Default::default()
			}
		};

		let mut OwnerMap = BBTreeMap::new();

		OwnerMap.insert("file:///a.rs".to_string(), vec![Marker("a")]);

		State.SetByOwner("rustc".to_string(), OwnerMap).await;

		assert_eq!(
			State.GetByOwnerAndResource("rustc", "file:///a.rs").len(),

			1
		);

		assert_eq!(State.GetByOwner("rustc").len(), 1);

		assert_eq!(State.GetAll().len(), 1);

		State
			.SetByOwnerAndResource(
				"rustc".to_string(),

				"file:///b.rs".to_string(),

				vec![Marker("b1"), Marker("b2")],
			)
			.await;

		assert_eq!(State.GetByOwner("rustc").len(), 2);

		assert_eq!(
			State.GetByOwnerAndResource("rustc", "file:///b.rs").len(),

			2
		);

		assert_eq!(
			State.GetByOwnerAndResource("rustc", "file:///a.rs")[0].Message,

			"a"
		);

		// Replacing one resource keeps its siblings.
		State
			.SetByOwnerAndResource(
				"rustc".to_string(),

				"file:///a.rs".to_string(),

				vec![Marker("a2")],
			)
			.await;

		assert_eq!(
			State.GetByOwnerAndResource("rustc", "file:///a.rs")[0].Message,

			"a2"
		);

		assert_eq!(State.GetByOwner("rustc").len(), 2);

		State.ClearByOwnerAndResource("rustc", "file:///b.rs").await;

		assert!(
			State.GetByOwnerAndResource("rustc", "file:///b.rs").is_empty()
		);

		assert_eq!(State.GetByOwner("rustc").len(), 1);

		State.ClearByOwner("rustc").await;

		assert!(State.GetByOwner("rustc").is_empty());

		assert!(State.GetAll().is_empty());

		State
			.SetByOwnerAndResource(
				"one".to_string(),

				"file:///x".to_string(),

				vec![Marker("x")],
			)
			.await;

		State
			.SetByOwnerAndResource(
				"two".to_string(),

				"file:///y".to_string(),

				vec![Marker("y")],
			)
			.await;

		State.ClearAll().await;

		assert!(State.GetAll().is_empty());
	});
}


use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use crate::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::DiagnosticsDiagnostics as DiagnosticsState;

use bbtree::unsync::BBTreeMap;

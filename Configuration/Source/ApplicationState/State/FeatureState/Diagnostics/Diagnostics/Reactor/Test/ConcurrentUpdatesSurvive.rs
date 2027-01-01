//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor::Test::ConcurrentUpdatesSurvive: ConcurrentUpdatesSurvive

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
		let State = DiagnosticsState::default();

		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				State
					.SetByOwnerAndResource(
						format!("owner{Index}"),

						"file:///shared.rs".to_string(),

						vec![MarkerDataDTO {
							Severity:8,
							Message:format!("message{Index}"),
							..Default::default()
						}],
					)
					.await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		assert_eq!(
			State.GetAll().len(),

			32,

			"every concurrent owner must survive"
		);

		for Index in 0..32 {
			let Markers = State.GetByOwnerAndResource(
				&format!("owner{Index}"),

				"file:///shared.rs",
			);

			assert_eq!(Markers.len(), 1);

			assert_eq!(Markers[0].Message, format!("message{Index}"));
		}

		// Concurrent writes to distinct resources of one owner must all land.
		let mut Siblings = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Siblings.push(tokio::spawn(async move {
				State
					.SetByOwnerAndResource(
						"shared-owner".to_string(),

						format!("file:///{Index}.rs"),

						vec![MarkerDataDTO {
							Severity:4,
							Message:format!("sibling{Index}"),
							..Default::default()
						}],
					)
					.await;
			}));
		}

		for Task in Siblings {
			Task.await.expect("sibling writer task");
		}

		assert_eq!(State.GetByOwner("shared-owner").len(), 32);

		for Index in 0..32 {
			assert_eq!(
				State.GetByOwnerAndResource(
					"shared-owner",

					&format!("file:///{Index}.rs"),
				)[0]
				.Message,

				format!("sibling{Index}")
			);
		}
	});
}

use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use crate::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::DiagnosticsDiagnostics as DiagnosticsState;

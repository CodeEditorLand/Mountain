//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Test::ProviderHandleCounter: ProviderHandleCounter

#[test]
fn Fn() {
	tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime")
		.block_on(async {
			let State = MarkerState::default();

			// The counter starts at 1 and returns the value before
			// incrementing.
			assert_eq!(
				State.GetNextSourceControlManagementProviderHandle().await,
				1
			);

			assert_eq!(
				State.GetNextSourceControlManagementProviderHandle().await,
				2
			);

			assert_eq!(
				State.GetNextSourceControlManagementProviderHandle().await,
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
}

use crate::ApplicationState::State::FeatureState::Diagnostics::Markers::Struct as MarkerState;

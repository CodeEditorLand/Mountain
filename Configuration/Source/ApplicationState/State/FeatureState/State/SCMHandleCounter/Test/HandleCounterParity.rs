//! # LibraryMountain::ApplicationState::State::FeatureState::State::SCMHandleCounter::Test::HandleCounterParity: HandleCounterParity

#[test]
fn Fn() {
	tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime")
		.block_on(async {
			let State = FeatureState::default();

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

			assert_eq!(State.SCMHandleCounter.Current(), 4);

			assert_eq!(State.SCMHandleCounter.Snapshot().SCMHandleCounter, 4);
		});
}

use crate::ApplicationState::State::FeatureState::State::Struct as FeatureState;

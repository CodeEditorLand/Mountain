//! # LibraryMountain::ApplicationState::State::ConfigurationState::FlushMemento: FlushMemento

impl StateConfigurationState {

	/// Awaits every registered persistence flush hook in registration order.
	///
	/// Scope writes await their actor reply (or apply synchronously) before
	/// returning, so when this completes the in-memory snapshots are current
	/// and every hook has finished. With no hooks registered this is a no-op
	/// beyond that guarantee; disk persistence is supplied by the boot or
	/// shutdown owner through `RegisterMementoFlushHook`.
	pub async fn FlushMemento(&self) {
		for Hook in self.MementoChangeRegistry.FlushHooks() {
			Hook().await;
		}
	}
}

use crate::ApplicationState::State::ConfigurationState::StateConfigurationState;

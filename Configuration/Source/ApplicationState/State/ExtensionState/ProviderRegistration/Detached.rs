//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::Detached: detached write bridge
//!
//! ## Contract
//!
//! - `RegisterProviderDetached(<handle>, <provider>)` and
//!   `UnregisterProviderDetached(<handle>)` spawn the typed reactor write on
//!   Tauri's async runtime and return immediately.
//! - `MUST` clone the reactor handle before spawning so the task owns no borrow
//!   of the caller.
//!
//! ## Limits
//!
//! - Fire-and-forget: the write is applied asynchronously in mailbox order, so
//!   a caller that must observe the result should await the async
//!   `RegisterProvider` / `UnregisterProvider` writers instead. This bridge
//!   exists for synchronous trait methods and sync notification dispatch that
//!   cannot await.

impl ExtensionStateProviderRegistrationRow {
	/// Spawns a typed `RegisterProvider` write on Tauri's async runtime.
	///
	/// Use from synchronous boundaries that cannot await; async callers should
	/// await `RegisterProvider` so the new snapshot is visible on return.
	pub fn RegisterProviderDetached(
		&self,

		handle: u32,

		provider: ProviderRegistrationDTO,
	) {
		let _ = self.Registrations.Replace_LanguageFeature(
			&format!("handle:{}", handle),
			&provider.SideCarIdentifier,
		);

		let Handle = self.LanguageProviders.clone();

		Hosted::Execution::Spawn::Tauri(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				Handle.RegisterProvider(handle, provider).await;
			},
		);
	}

	/// Spawns a typed `UnregisterProvider` write on Tauri's async runtime.
	///
	/// Use from synchronous boundaries that cannot await; async callers should
	/// await `UnregisterProvider` so the new snapshot is visible on return.
	pub fn UnregisterProviderDetached(&self, handle: u32) {
		let _ = self
			.Registrations
			.Release_LanguageFeature(&format!("handle:{}", handle));

		let Handle = self.LanguageProviders.clone();

		Hosted::Execution::Spawn::Tauri(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				let _ = Handle.UnregisterProvider(handle).await;
			},
		);
	}

	/// Spawns a typed `Clear` write on Tauri's async runtime.
	///
	/// Use from synchronous boundaries that cannot await; async callers should
	/// await `Clear` so the empty snapshot is visible on return.
	pub fn ClearDetached(&self) {
		let _ = self.Registrations.Release_Family(
			Common::Generated::ProviderRegistration::Family::LanguageFeatures,
		);

		let Handle = self.LanguageProviders.clone();

		Hosted::Execution::Spawn::Tauri(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				let _ = Handle.Clear().await;
			},
		);
	}
}

use crate::ApplicationState::{
	DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	State::ExtensionState::ProviderRegistration::ExtensionStateProviderRegistrationRow,
};

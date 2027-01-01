//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::Command: Command

use tokio::sync::oneshot;

use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO;

/// Typed commands accepted by the provider registration reactor.
pub enum Command {
	/// Inserts or replaces the provider stored under `handle`.
	RegisterProvider {
		/// Provider handle the registration is stored under.
		handle: u32,

		/// Complete provider registration to store.
		provider: ProviderRegistrationDTO,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes the provider stored under `handle` when present.
	UnregisterProvider {
		/// Provider handle to remove.
		handle: u32,

		/// Reports whether a provider existed under `handle`.
		reply: oneshot::Sender<bool>,
	},

	/// Removes every registered provider.
	Clear {
		/// Reports how many providers were removed.
		reply: oneshot::Sender<usize>,
	},
}

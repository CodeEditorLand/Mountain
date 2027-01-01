//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::Command: Command

use tokio::sync::oneshot;

use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO;

/// Typed commands accepted by the scanned extensions reactor.
pub enum Command {
	/// Inserts or replaces the extension stored under `identifier`.
	AddOrUpdate {
		/// Extension identifier the description is stored under.
		identifier: String,

		/// Complete extension description to store.
		extension: ExtensionDescriptionStateDTO,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes the extension stored under `identifier` when present.
	Remove {
		/// Extension identifier to remove.
		identifier: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Drops every scanned extension.
	Clear {
		/// Completes after the empty snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Replaces every scanned extension with the supplied map.
	SetAll {
		/// Complete replacement map keyed by identifier.
		extensions: BBTreeMap<String, ExtensionDescriptionStateDTO>,

		/// Completes after the replacement snapshot has been published.
		reply: oneshot::Sender<()>,
	},
}

use bbtree::unsync::BBTreeMap;

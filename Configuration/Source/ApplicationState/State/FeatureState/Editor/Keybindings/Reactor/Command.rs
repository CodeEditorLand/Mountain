//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::Command: Command

/// Typed commands accepted by the keybinding-state reactor.
pub enum Command {
	/// Registers a dynamic keybinding with no source, displacing every existing
	/// entry for the same command id and appending the new entry.
	AddKeybinding {
		/// Command identifier to replace.
		command_id: String,

		/// Key expression to store.
		keybinding: String,

		/// Optional when-clause.
		when: Option<String>,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Registers a dynamic keybinding owned by a source, replacing only that
	/// source's previous entry for the same command id and appending the new
	/// entry.
	AddKeybindingFromSource {
		/// Command identifier to replace for this source.
		command_id: String,

		/// Key expression to store.
		keybinding: String,

		/// Optional when-clause.
		when: Option<String>,

		/// Origin of the entry.
		source: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes every entry for a command id.
	RemoveKeybinding {
		/// Command identifier to remove.
		command_id: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes every entry registered by a source and replies with the number
	/// removed.
	RemoveKeybindingsBySource {
		/// Origin whose entries are removed.
		source: String,

		/// Completes with the removed count after the new snapshot has been
		/// published.
		reply: oneshot::Sender<usize>,
	},

	/// Caches a resolved rule list under the stamp it was built from.
	SetResolvedCache {
		/// Revision and user-file stamp the rules were built from.
		stamp: ResolvedKeybindingStamp,

		/// Serialized resolved rule list.
		rules: serde_json::Value,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},
}

use tokio::sync::oneshot;

use crate::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingStamp::KeybindingsResolvedKeybindingStamp as ResolvedKeybindingStamp;

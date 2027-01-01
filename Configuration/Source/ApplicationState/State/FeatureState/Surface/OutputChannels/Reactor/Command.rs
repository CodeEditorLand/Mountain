//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Command: Command

use tokio::sync::oneshot;

use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO;

/// Typed commands accepted by the output channels reactor.
pub enum Command {
	/// Inserts or replaces a channel row and publishes a new snapshot.
	AddOrUpdate {
		/// Channel id.
		id: String,

		/// Complete channel state to store.
		channel: OutputChannelStateDTO,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Inserts a channel row only when the id is absent.
	AddIfAbsent {
		/// Channel id.
		id: String,

		/// Channel state to store when absent.
		channel: OutputChannelStateDTO,

		/// Reports whether the row was inserted.
		reply: oneshot::Sender<bool>,
	},

	/// Removes a channel row when present.
	Remove {
		/// Channel id.
		id: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Drops every channel row.
	Clear {
		/// Completes after the empty snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Inserts a default row when absent and sets its name only when empty.
	Register {
		/// Channel id.
		id: String,

		/// Display name applied only to an empty stored name.
		name: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Inserts a default row when absent and appends retained text to it.
	RecordAppend {
		/// Channel id.
		id: String,

		/// Text retained through the DTO's own byte cap.
		text: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Appends to an existing channel buffer with the provider's 10 MB trim.
	AppendContent {
		/// Channel id.
		id: String,

		/// Text to append.
		value: String,

		/// Reports `Some(())` when the channel existed.
		reply: oneshot::Sender<Option<()>>,
	},

	/// Replaces an existing channel buffer.
	ReplaceContent {
		/// Channel id.
		id: String,

		/// Complete replacement buffer.
		value: String,

		/// Reports `Some(())` when the channel existed.
		reply: oneshot::Sender<Option<()>>,
	},

	/// Clears an existing channel buffer.
	ClearContent {
		/// Channel id.
		id: String,

		/// Reports `Some(())` when the channel existed.
		reply: oneshot::Sender<Option<()>>,
	},

	/// Sets an existing channel's visibility flag.
	SetVisibility {
		/// Channel id.
		id: String,

		/// New visibility value.
		visible: bool,

		/// Reports `Some(())` when the channel existed.
		reply: oneshot::Sender<Option<()>>,
	},

	/// Hides every other channel and marks the named channel visible.
	Reveal {
		/// Channel id to reveal.
		id: String,

		/// Reports `Some(())` when the named channel existed.
		reply: oneshot::Sender<Option<()>>,
	},
}

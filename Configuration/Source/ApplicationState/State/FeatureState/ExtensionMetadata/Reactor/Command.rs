//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Command: Command

use serde_json::{Map, Value};
use tokio::sync::oneshot;

use super::Snapshot::ReactorSnapshotTypeType as SnapshotMap;

/// Typed commands accepted by the extension metadata reactor.
pub enum Command {
	/// Shallow-merges `metadata` into the stored object under `id`, creating
	/// the entry when missing, and replies with the merged object.
	Merge {
		/// Extension identifier the metadata is stored under.
		id: String,

		/// Metadata fields to merge into the stored object.
		metadata: Map<String, Value>,

		/// Completes with the merged object after the new snapshot is
		/// published.
		reply: oneshot::Sender<Value>,
	},

	/// Reads the stored metadata object for `id`.
	Get {
		/// Extension identifier to read.
		id: String,

		/// Completes with the stored object, or `None` when absent.
		reply: oneshot::Sender<Option<Value>>,
	},

	/// Drops the stored metadata object for `id`.
	Remove {
		/// Extension identifier to remove.
		id: String,

		/// Completes with whether an entry existed, after the new snapshot is
		/// published.
		reply: oneshot::Sender<bool>,
	},

	/// Drops every stored metadata object.
	Clear {
		/// Completes with how many entries were removed, after the empty
		/// snapshot is published.
		reply: oneshot::Sender<usize>,
	},

	/// Reads a detached copy of the whole metadata map.
	GetAll {
		/// Completes with the map in ascending identifier order.
		reply: oneshot::Sender<SnapshotMap>,
	},

	/// Reads the number of stored metadata objects.
	Len {
		/// Completes with the current entry count.
		reply: oneshot::Sender<usize>,
	},

	/// Reads whether an entry exists for `id`.
	Contains {
		/// Extension identifier to probe.
		id: String,

		/// Completes with whether the entry exists.
		reply: oneshot::Sender<bool>,
	},
}

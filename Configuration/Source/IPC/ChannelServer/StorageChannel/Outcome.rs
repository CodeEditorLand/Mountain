//! # LibraryMountain::IPC::ChannelServer::StorageChannel::Outcome: result of one storage channel call: the JSON reply plus the change list for `onDidChangeStorage` publication

/// Result of one storage channel call: the JSON reply plus the change list
/// for `onDidChangeStorage` publication.
#[derive(Clone, Debug, Default)]
pub struct StorageChannelOutcomeRow {
	/// Reply value returned to the caller.
	pub Value: Value,

	/// Storage changes: `(key, Some(value))` written, `(key, None)` deleted.
	pub Changes: Vec<(String, Option<Value>)>,
}

use serde_json::Value;

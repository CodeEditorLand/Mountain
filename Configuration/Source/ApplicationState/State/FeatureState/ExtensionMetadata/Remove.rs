//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Remove: Remove

/// Drops the stored metadata object for `ID`; returns whether it existed.
///
/// Default mode only: synchronous removal under the process-global mutex.
#[cfg(not(feature = "ReactorExtensionMetadata"))]
pub fn Fn(ID:&str) -> bool { Store().lock().remove(&ID.to_string()).is_some() }

/// Drops the stored metadata object for `ID`; returns whether it existed.
///
/// # Reactor mode
///
/// Under `ReactorExtensionMetadata` this is an `async fn`: it sends the typed
/// `Remove` command to the process-global metadata reactor, which removes the
/// entry from its owned map, publishes a new immutable snapshot and replies
/// whether an entry existed. The default mode signature is synchronous.
#[cfg(feature = "ReactorExtensionMetadata")]
pub async fn Fn(ID:&str) -> bool {

	match Store().Remove(ID).await {
		Some(Removed) => Removed,

		None => {
			dev_log!(
				"extensions",

				"warn: [ExtensionMetadata] metadata reactor is not accepting \
				 commands; remove skipped"
			);

			false
		},
	}
}

use std::sync::OnceLock;

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

use crate::ApplicationState::State::FeatureState::ExtensionMetadata::Store::Fn as Store;

#[cfg(feature = "ReactorExtensionMetadata")]
use crate::dev_log;

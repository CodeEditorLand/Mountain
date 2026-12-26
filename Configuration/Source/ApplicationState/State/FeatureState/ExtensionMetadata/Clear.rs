//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Clear: Clear

/// Drops every stored metadata object; returns how many were removed.
///
/// Default mode only: synchronous clear under the process-global mutex.
#[cfg(not(feature = "ReactorExtensionMetadata"))]
pub fn Fn() -> usize {

	let mut Guard = Store().lock();

	let mut Keys:Vec<String> = Vec::new();

	let _ = Guard.scan::<String, ()>(.., |Key, _| {
		Keys.push(Key.clone());

		std::ops::ControlFlow::Continue(())
	});

	let mut Removed = 0usize;

	for Key in Keys {
		if Guard.remove(&Key).is_some() {
			Removed += 1;
		}
	}

	Removed
}

/// Drops every stored metadata object; returns how many were removed.
///
/// # Reactor mode
///
/// Under `ReactorExtensionMetadata` this is an `async fn`: it sends the typed
/// `Clear` command to the process-global metadata reactor, which drops every
/// entry from its owned map, publishes the empty immutable snapshot and
/// replies with the number of removed entries. The default mode signature is
/// synchronous.
#[cfg(feature = "ReactorExtensionMetadata")]
pub async fn Fn() -> usize {

	match Store().Clear().await {
		Some(Removed) => Removed,

		None => {
			dev_log!(
				"extensions",

				"warn: [ExtensionMetadata] metadata reactor is not accepting \
				 commands; clear skipped"
			);

			0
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

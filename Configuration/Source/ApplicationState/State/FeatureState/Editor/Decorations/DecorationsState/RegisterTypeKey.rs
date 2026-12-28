//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::RegisterTypeKey: RegisterTypeKey

impl Struct {

	/// Mark a decoration type key as registered (lazy-register).
	#[cfg(not(feature = "ReactorDecorations"))]
	pub fn RegisterTypeKey(&self, Key:&str) -> bool {
		if self
			.Registrations
			.Register_Decoration(Key, "Mountain/Decorations")
			.is_err()

		{
			return false;
		}

		let mut Guard = self.KnownTypeKeys.lock();

		let _ = Guard.insert(Key.to_owned());

		true
	}

	/// Mark a decoration type key as registered (lazy-register) through the
	/// owning type-key reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDecorations` this is an `async fn` that awaits the typed
	/// `RegisterTypeKey` command's reply after the new snapshot is published.
	/// The reply is `true` only when the key was not already known, matching
	/// the default mode.
	#[cfg(feature = "ReactorDecorations")]
	pub async fn RegisterTypeKey(&self, Key:&str) -> bool {
		if self
			.Registrations
			.Register_Decoration(Key, "Mountain/Decorations")
			.is_err()

		{
			return false;
		}

		self.KnownTypeKeys.RegisterTypeKey(Key).await
	}
}

use std::collections::HashMap;

use std::sync::Arc;

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::Value;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Struct;

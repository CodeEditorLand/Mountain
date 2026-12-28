//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Remove: Remove

impl Struct {

	/// Removes a webview by its ID.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn Remove(&self, id:&str) {
		self.ActiveWebviews.remove(id);

		dev_log!("extensions", "[WebviewState] Webview removed: {}", id);
	}

	/// Removes a webview by its ID through the owning reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorSurfaceState` this is an `async fn` that awaits the typed
	/// `Remove` command's reply after the new snapshot is published. The
	/// default mode signature is the synchronous map removal.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn Remove(&self, id:&str) {
		self.Webviews.Remove(id).await;

		dev_log!("extensions", "[WebviewState] Webview removed: {}", id);
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::WebviewState::Struct,
	},
	dev_log,
};

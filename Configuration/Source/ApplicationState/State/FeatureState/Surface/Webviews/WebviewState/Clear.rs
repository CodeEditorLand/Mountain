//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Clear: Clear

impl Struct {

	/// Clears all active webviews.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn Clear(&self) {
		let mut IDs = Vec::new();

		let _ = self.ActiveWebviews.scan::<String, ()>(.., |ID, _| {
			IDs.push(ID.clone());

			std::ops::ControlFlow::Continue(())
		});

		for ID in IDs {
			self.ActiveWebviews.remove(&ID);
		}

		dev_log!("extensions", "[WebviewState] All webviews cleared");
	}

	/// Clears all active webviews through the owning reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorSurfaceState` this is an `async fn` that awaits the typed
	/// `Clear` command's reply after the empty active table is published. The
	/// view-provider, serializer and runtime tables are left untouched, as in
	/// default mode.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn Clear(&self) {
		self.Webviews.Clear().await;

		dev_log!("extensions", "[WebviewState] All webviews cleared");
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

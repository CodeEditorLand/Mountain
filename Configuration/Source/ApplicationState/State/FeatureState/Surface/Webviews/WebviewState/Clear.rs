//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Clear: Clear

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;

impl Struct {
	/// Clears all active webviews.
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
}

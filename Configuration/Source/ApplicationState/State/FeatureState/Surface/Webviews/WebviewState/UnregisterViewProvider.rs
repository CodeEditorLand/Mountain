//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::UnregisterViewProvider: UnregisterViewProvider

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewProviderRegistration::Struct as WebviewProviderRegistration;

impl Struct {
	/// Removes and returns the view provider registered for `ViewID`.
	pub fn UnregisterViewProvider(
		&self,

		ViewID:&str,
	) -> Option<WebviewProviderRegistration> {
		let Removed = self.ViewProviders.remove(ViewID);

		if Removed.is_some() {
			dev_log!(
				"extensions",
				"[WebviewState] View provider removed: {}",
				ViewID
			);
		}

		Removed
	}
}

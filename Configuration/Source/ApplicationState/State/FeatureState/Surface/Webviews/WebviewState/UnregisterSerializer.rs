//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::UnregisterSerializer: UnregisterSerializer

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewProviderRegistration::Struct as WebviewProviderRegistration;

impl Struct {
	/// Removes and returns the panel serializer registered for `ViewType`.
	pub fn UnregisterSerializer(
		&self,

		ViewType:&str,
	) -> Option<WebviewProviderRegistration> {
		let Removed = self.Serializers.remove(ViewType);

		if Removed.is_some() {
			dev_log!(
				"extensions",
				"[WebviewState] Panel serializer removed: {}",
				ViewType
			);
		}

		Removed
	}
}

//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::RegisterSerializer: RegisterSerializer

impl Struct {
	/// Stores the panel serializer registered for `ViewType`.
	pub fn RegisterSerializer(
		&self,

		ViewType:String,

		Registration:WebviewProviderRegistration,
	) {
		let _ = self.Serializers.insert(ViewType, Registration);

		dev_log!("extensions", "[WebviewState] Panel serializer registered");
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewProviderRegistration::Struct as WebviewProviderRegistration;

//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::RegisterViewProvider: RegisterViewProvider

impl Struct {
	/// Stores the view provider registered for `ViewID`.
	pub fn RegisterViewProvider(
		&self,

		ViewID:String,

		Registration:WebviewProviderRegistration,
	) {
		let _ = self.ViewProviders.insert(ViewID, Registration);

		dev_log!("extensions", "[WebviewState] View provider registered");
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

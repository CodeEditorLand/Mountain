//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::GetViewProvider: GetViewProvider

impl Struct {
	/// Returns the view provider registered for `ViewID`.
	pub fn GetViewProvider(
		&self,

		ViewID:&str,
	) -> Option<WebviewProviderRegistration> {
		self.ViewProviders.read(ViewID, |_, Registration| Registration.clone())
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

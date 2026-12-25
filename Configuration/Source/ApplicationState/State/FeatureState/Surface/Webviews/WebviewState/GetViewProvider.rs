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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::{
			WebviewProviderRegistration::Struct as WebviewProviderRegistration,
			WebviewState::Struct,
		},
	},
	dev_log,
};

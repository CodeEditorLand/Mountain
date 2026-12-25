//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::GetSerializer: GetSerializer

impl Struct {
	/// Returns the panel serializer registered for `ViewType`.
	pub fn GetSerializer(
		&self,

		ViewType:&str,
	) -> Option<WebviewProviderRegistration> {
		self.Serializers.read(ViewType, |_, Registration| Registration.clone())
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

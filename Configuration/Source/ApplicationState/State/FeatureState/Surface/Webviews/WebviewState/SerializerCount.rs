//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::SerializerCount: SerializerCount

impl Struct {
	/// Returns how many panel serializers are registered.
	pub fn SerializerCount(&self) -> usize {
		self.Serializers.range_cloned::<String, _>(..).count()
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;

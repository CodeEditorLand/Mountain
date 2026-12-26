//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::SerializerCount: SerializerCount

impl Struct {

	/// Returns how many panel serializers are registered.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn SerializerCount(&self) -> usize {
		self.Serializers.range_cloned::<String, _>(..).count()
	}

	/// Returns how many panel serializers are registered in the latest
	/// immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn SerializerCount(&self) -> usize {
		self.Webviews.Read(|Tables| Tables.Serializers.len())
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

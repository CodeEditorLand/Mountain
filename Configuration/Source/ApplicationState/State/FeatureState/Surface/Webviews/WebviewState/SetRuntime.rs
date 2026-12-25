//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::SetRuntime: SetRuntime

impl Struct {
	/// Stores the runtime entry for `ID`.
	pub fn SetRuntime(&self, ID:String, Runtime:WebviewRuntime) {
		let _ = self.Runtime.insert(ID, Runtime);
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::{
			WebviewRuntime::Struct as WebviewRuntime,
			WebviewState::Struct,
		},
	},
	dev_log,
};

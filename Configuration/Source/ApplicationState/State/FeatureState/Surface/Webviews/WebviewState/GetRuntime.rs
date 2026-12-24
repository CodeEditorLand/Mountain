//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::GetRuntime: GetRuntime

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime::Struct as WebviewRuntime;

impl Struct {
	/// Returns the runtime entry for `ID`.
	pub fn GetRuntime(&self, ID:&str) -> Option<WebviewRuntime> {
		self.Runtime.read(ID, |_, Runtime| Runtime.clone())
	}
}

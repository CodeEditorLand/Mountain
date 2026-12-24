//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::UpdateRuntime: UpdateRuntime

impl Struct {
	/// Applies `Update` to the runtime entry for `ID`; answers whether the
	/// entry existed.
	pub fn UpdateRuntime(
		&self,

		ID:&str,

		Update:impl FnOnce(&mut WebviewRuntime),
	) -> bool {
		self.Runtime.update(ID, |_, Runtime| Update(Runtime)).is_some()
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime::Struct as WebviewRuntime;

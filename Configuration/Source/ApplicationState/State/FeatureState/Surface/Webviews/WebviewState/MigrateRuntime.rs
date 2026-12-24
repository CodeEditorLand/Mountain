//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::MigrateRuntime: MigrateRuntime

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;

impl Struct {
	/// Moves the runtime entry for `FromID` to `ToID`; answers whether a
	/// source entry existed.
	pub fn MigrateRuntime(&self, FromID:&str, ToID:&str) -> bool {
		match self.RemoveRuntime(FromID) {
			Some(mut Runtime) => {
				Runtime.Handle = ToID.to_string();

				self.SetRuntime(ToID.to_string(), Runtime);

				true
			},

			None => false,
		}
	}
}

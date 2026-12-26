//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::MigrateRuntime: MigrateRuntime

impl Struct {

	/// Moves the runtime entry for `FromID` to `ToID`; answers whether a
	/// source entry existed.
	#[cfg(not(feature = "ReactorSurfaceState"))]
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

	/// Moves the runtime entry for `FromID` to `ToID` through the owning
	/// reactor; answers whether a source entry existed.
	///
	/// Under `ReactorSurfaceState` this is an `async fn` that performs the
	/// remove, handle rewrite and re-insert as one command and publishes one
	/// snapshot. The default mode signature is synchronous.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn MigrateRuntime(&self, FromID:&str, ToID:&str) -> bool {
		self.Webviews.MigrateRuntime(FromID, ToID).await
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

//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Count: Count

impl WebviewsWebviewState {

	/// Gets the count of active webviews.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.ActiveWebviews.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Gets the count of active webviews in the latest immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn Count(&self) -> usize {
		self.Webviews.Read(|Tables| Tables.ActiveWebviews.len())
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::WebviewState::WebviewsWebviewState,
	},
	dev_log,
};

//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Count: Count

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct;

impl Struct {
	/// Gets the count of active webviews.
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.ActiveWebviews.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}
}

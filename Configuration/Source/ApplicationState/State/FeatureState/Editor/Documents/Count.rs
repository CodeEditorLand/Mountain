//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Count: Count

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Struct as DocumentStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::Documents::Struct;

impl Struct {
	/// Gets the count of open documents.
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.OpenDocuments.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}
}

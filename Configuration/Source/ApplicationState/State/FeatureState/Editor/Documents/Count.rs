//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Count: Count

impl Struct {
	/// Gets the count of open documents.
	#[cfg(not(feature = "ReactorDocuments"))]
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.OpenDocuments.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Gets the count of open documents from the latest immutable snapshot.
	#[cfg(feature = "ReactorDocuments")]
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.OpenDocuments.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}
}

use std::sync::Arc;


use crate::{
	ApplicationState::{
		DTO::Document::DocumentStateDTO::Struct as DocumentStateDTO,
		State::FeatureState::Editor::Documents::Struct,
	},
	dev_log,
};

//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Count: Count

impl ExtensionStateScannedExtensionsRow {

	/// Gets the count of scanned extensions.
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.ScannedExtensions.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}
}

use std::sync::Arc;


use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
		State::ExtensionState::ScannedExtensions::ExtensionStateScannedExtensionsRow,
	},
	dev_log,
};

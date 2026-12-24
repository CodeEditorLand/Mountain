//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Count: Count

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ExtensionState::ScannedExtensions::Struct;

impl Struct {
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

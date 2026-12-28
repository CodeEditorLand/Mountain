//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Count: Count

impl Struct {

	/// Gets the count of active tree views.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.ActiveTreeViews.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Gets the count of active tree views in the latest immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn Count(&self) -> usize {
		self.ActiveTreeViews.Read(|Views| Views.len())
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Surface::TreeViewStateDTO::Struct as TreeViewStateDTO,
		State::FeatureState::Surface::TreeViews::Struct,
	},
	dev_log,
};

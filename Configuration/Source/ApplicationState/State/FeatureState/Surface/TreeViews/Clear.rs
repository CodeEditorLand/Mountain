//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Clear: Clear

impl Struct {

	/// Clears all active tree views.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn Clear(&self) {
		let mut IDs = Vec::new();

		let _ = self.ActiveTreeViews.scan::<String, ()>(.., |ID, _| {
			IDs.push(ID.clone());

			std::ops::ControlFlow::Continue(())
		});

		for ID in IDs {
			self.ActiveTreeViews.remove(&ID);
		}

		dev_log!("extensions", "[TreeViewState] All tree views cleared");
	}

	/// Clears all active tree views through the owning reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorSurfaceState` this is an `async fn` that awaits the typed
	/// `Clear` command's reply after the empty snapshot is published. The
	/// default mode signature is the synchronous map clear.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn Clear(&self) {
		self.ActiveTreeViews.Clear().await;

		dev_log!("extensions", "[TreeViewState] All tree views cleared");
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

//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::SetExpanded: SetExpanded

impl SurfaceTreeViews {
	/// Records whether the tree item under `handle` is expanded for the view
	/// under `id`.
	///
	/// Does nothing when `id` is not registered: `BBTreeMap::update` runs the
	/// closure only on an existing entry.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn SetExpanded(&self, id: &str, handle: &str, expanded: bool) {
		self.ActiveTreeViews.update(id, |_, entry| {
			entry.SetExpanded(handle, expanded);
		});
	}

	/// Records whether the tree item under `handle` is expanded through the
	/// owning reactor; no-op when `id` is not registered.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn SetExpanded(&self, id: &str, handle: &str, expanded: bool) {
		let Handle = handle.to_string();

		let _ = self
			.ActiveTreeViews
			.Update(id, move |_, entry| {
				entry.SetExpanded(&Handle, expanded);
			})
			.await;
	}
}

use crate::ApplicationState::State::FeatureState::Surface::TreeViews::SurfaceTreeViews;

//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::SetSelection: SetSelection

impl SurfaceTreeViews {
	/// Replaces the ordered selected handles for the view under `id`.
	///
	/// Does nothing when `id` is not registered: `BBTreeMap::update` runs the
	/// closure only on an existing entry.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn SetSelection(&self, id: &str, handles: Vec<String>) {
		self.ActiveTreeViews.update(id, |_, entry| {
			entry.SetSelection(handles.clone());
		});
	}

	/// Replaces the ordered selected handles through the owning reactor;
	/// no-op when `id` is not registered.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn SetSelection(&self, id: &str, handles: Vec<String>) {
		let _ = self
			.ActiveTreeViews
			.Update(id, move |_, entry| {
				entry.SetSelection(handles);
			})
			.await;
	}
}

use crate::ApplicationState::State::FeatureState::Surface::TreeViews::SurfaceTreeViews;

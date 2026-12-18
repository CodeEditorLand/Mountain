//! # Mountain::ApplicationState::State::FeatureState::Webviews
//!
//! ## What this is
//!
//! Active webview panel state: a `BBTreeMap` of `WebviewStateDTO` keyed by id
//! with `GetAll`, `Get`, `AddOrUpdate`, `Remove`, `Clear`, `Count`, `Contains`,
//! `MarkReady`, `SetHtml` and `GetHtml`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: a missing id yields `None`.

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{ApplicationState::DTO::WebviewStateDTO::WebviewStateDTO, dev_log};

/// Active webviews state containing webviews by ID.
#[derive(Clone)]
pub struct WebviewState {
	/// Active webviews organized by ID.
	pub ActiveWebviews:Arc<BBTreeMap<String, WebviewStateDTO>>,
}

impl Default for WebviewState {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[WebviewState] Initializing default webview state..."
		);

		Self { ActiveWebviews:Arc::new(BBTreeMap::new()) }
	}
}

impl WebviewState {
	/// Gets all active webviews.
	pub fn GetAll(&self) -> HashMap<String, WebviewStateDTO> {
		self.ActiveWebviews.range_cloned::<String, _>(..).collect()
	}

	/// Gets a webview by its ID.
	pub fn Get(&self, id:&str) -> Option<WebviewStateDTO> {
		self.ActiveWebviews.read(id, |_, Webview| Webview.clone())
	}

	/// Adds or updates a webview.
	pub fn AddOrUpdate(&self, id:String, webview:WebviewStateDTO) {
		let _ = self.ActiveWebviews.insert(id, webview);

		dev_log!("extensions", "[WebviewState] Webview added/updated");
	}

	/// Removes a webview by its ID.
	pub fn Remove(&self, id:&str) {
		self.ActiveWebviews.remove(id);

		dev_log!("extensions", "[WebviewState] Webview removed: {}", id);
	}

	/// Clears all active webviews.
	pub fn Clear(&self) {
		let mut IDs = Vec::new();

		let _ = self.ActiveWebviews.scan::<String, ()>(.., |ID, _| {
			IDs.push(ID.clone());

			std::ops::ControlFlow::Continue(())
		});

		for ID in IDs {
			self.ActiveWebviews.remove(&ID);
		}

		dev_log!("extensions", "[WebviewState] All webviews cleared");
	}

	/// Gets the count of active webviews.
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.ActiveWebviews.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Checks if a webview exists.
	pub fn Contains(&self, id:&str) -> bool {
		self.ActiveWebviews.contains_key(id)
	}

	/// Marks the webview `id` ready; answers whether the id was present.
	pub fn MarkReady(&self, id:&str) -> bool {
		self.ActiveWebviews
			.update(id, |_, Webview| {
				Webview.MarkReady();
			})
			.is_some()
	}

	/// Stores the webview `id`'s last HTML content; answers whether the id
	/// was present.
	pub fn SetHtml(&self, id:&str, Html:String) -> bool {
		self.ActiveWebviews
			.update(id, |_, Webview| {
				Webview.UpdateHtml(Html.clone());
			})
			.is_some()
	}

	/// The last HTML stored for the webview `id`, if any.
	pub fn GetHtml(&self, id:&str) -> Option<String> {
		self.ActiveWebviews.read(id, |_, Webview| Webview.Html.clone())
	}
}

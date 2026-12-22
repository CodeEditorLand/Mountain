//! # LibraryMountain::ApplicationState::State::FeatureState::Webviews: webview panel table
//!
//! ## Contract
//!
//! - `WebviewState`: holds `ActiveWebviews`, a `BBTreeMap<String,
//!   WebviewStateDTO>` keyed by view id behind `Arc`.
//! - `GetAll() -> HashMap<String, WebviewStateDTO>` and `Get(<ID>) ->
//!   Option<WebviewStateDTO>`: clones of the stored panels.
//! - `AddOrUpdate(<ID>, <Webview>) -> ()`, `Remove(<ID>) -> ()`, `Clear() ->
//!   ()`, `Count() -> usize` and `Contains(<ID>) -> bool`: mutate and report
//!   the table.
//! - `MarkReady(<ID>) -> bool` and `SetHTML(<ID>, <HTML>) -> bool`: apply the
//!   change to the entry under `<ID>` and report whether it was present.
//! - `GetHTML(<ID>) -> Option<String>`: the stored HTML for `<ID>`.
//! - `MUST` hand out clones: a value from `Get` or `GetAll` is detached from
//!   the stored panel.
//! - Refuses an unknown `<ID>`: `Get` and `GetHTML` return `None`, `MarkReady`
//!   and `SetHTML` return `false` (mechanism: `Option`, `bool`).
//!
//! ## Limits
//!
//! - `MarkReady` and `SetHTML` do not create a missing entry;
//!   `BBTreeMap::update` yields no entry for an unknown id.
//! - `AddOrUpdate` ignores the `Result` from `BBTreeMap::insert`; `Remove` and
//!   `Clear` ignore the removed value.
//! - `GetAll` collects into a `HashMap`, so its iteration order is unspecified.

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
	pub fn SetHTML(&self, id:&str, HTML:String) -> bool {
		self.ActiveWebviews
			.update(id, |_, Webview| {
				Webview.UpdateHTML(HTML.clone());
			})
			.is_some()
	}

	/// The last HTML stored for the webview `id`, if any.
	pub fn GetHTML(&self, id:&str) -> Option<String> {
		self.ActiveWebviews.read(id, |_, Webview| Webview.HTML.clone())
	}
}

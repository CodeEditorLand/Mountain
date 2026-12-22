//! # LibraryMountain::RPC::Windows: window-management service
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: constructs the window-management service handle
//!   with an empty window registry.
//! - `Default::default() -> Self`: delegates to `Struct::new`.
//! - `Upsert(WindowRecord)`: inserts or replaces one window by `Label`.
//! - `Remove(&str) -> bool`, `SetTitle(&str, String) -> bool`,
//!   `SetVisible(&str, bool) -> bool` and `SetFocused(&str, bool) -> bool`:
//!   mutate one registered window and report whether the label was present.
//! - `List() -> Vec<WindowRecord>`, `Focused() -> Option<WindowRecord>` and
//!   `Count() -> usize`: read the registry.
//! - `MUST` be absent unless the `grove` or `cocoon` feature is enabled
//!   (mechanism: `#[cfg(any(feature = "grove", feature = "cocoon"))]` on the
//!   type and its impls).
//! - Refuses an unknown window label with `false` / `None` (mechanism:
//!   `Option`).
//!
//! ## Limits
//!
//! - Tracks window metadata only; it does not create, close or focus a Tauri
//!   webview window (the Tauri window manager owns those). Callers that need
//!   OS-level effects must pair a registry update with the Tauri window API.
//! - Recovers a poisoned registry lock by taking the inner guard.
//! - Nothing at this level when `grove` and `cocoon` are disabled: the type
//!   does not exist.
#[cfg(any(feature = "grove", feature = "cocoon"))]
use std::{
	collections::BTreeMap,
	sync::{Arc, Mutex},
};

#[cfg(any(feature = "grove", feature = "cocoon"))]
use serde::{Deserialize, Serialize};

/// One tracked window's metadata.
#[cfg(any(feature = "grove", feature = "cocoon"))]
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct WindowRecord {

	/// Stable window label (Tauri's window label / VS Code's window id).
	pub Label:String,

	/// Window title as last reported.
	pub Title:String,

	/// Whether the window is currently visible.
	pub Visible:bool,

	/// Whether the window currently holds focus.
	pub Focused:bool,
}

/// Window-management service handle.
#[cfg(any(feature = "grove", feature = "cocoon"))]
#[derive(Clone)]
pub struct Struct {

	/// Registered windows keyed by label.
	Windows:Arc<Mutex<BTreeMap<String, WindowRecord>>>,
}

#[cfg(any(feature = "grove", feature = "cocoon"))]
impl Struct {

	/// Creates a new window-management service handle.
	pub fn new() -> Self {
		Self { Windows:Arc::new(Mutex::new(BTreeMap::new())) }
	}

	/// Inserts or replaces one window record.
	pub fn Upsert(&self, Record:WindowRecord) {
		let mut Guard = self
			.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		let _ = Guard.insert(Record.Label.clone(), Record);
	}

	/// Removes a window record, reporting whether it existed.
	pub fn Remove(&self, Label:&str) -> bool {
		let mut Guard = self
			.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		Guard.remove(Label).is_some()
	}

	/// Sets a window's title, reporting whether the label existed.
	pub fn SetTitle(&self, Label:&str, Title:String) -> bool {
		let mut Guard = self
			.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		match Guard.get_mut(Label) {
			Some(Window) => {
				Window.Title = Title;

				true
			},

			None => false,
		}
	}

	/// Sets a window's visibility, reporting whether the label existed.
	pub fn SetVisible(&self, Label:&str, Visible:bool) -> bool {
		let mut Guard = self
			.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		match Guard.get_mut(Label) {
			Some(Window) => {
				Window.Visible = Visible;

				true
			},

			None => false,
		}
	}

	/// Sets a window's focus flag, reporting whether the label existed.
	pub fn SetFocused(&self, Label:&str, Focused:bool) -> bool {
		let mut Guard = self
			.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		match Guard.get_mut(Label) {
			Some(Window) => {
				Window.Focused = Focused;

				true
			},

			None => false,
		}
	}

	/// Returns every registered window in label order.
	pub fn List(&self) -> Vec<WindowRecord> {
		let Guard = self
			.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		Guard.values().cloned().collect()
	}

	/// Returns the first focused window, if any.
	pub fn Focused(&self) -> Option<WindowRecord> {
		let Guard = self
			.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		Guard.values().find(|Window| Window.Focused).cloned()
	}

	/// Returns the number of registered windows.
	pub fn Count(&self) -> usize {
		let Guard = self
			.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		Guard.len()
	}
}

#[cfg(any(feature = "grove", feature = "cocoon"))]
impl Default for Struct {

	/// Creates a new window-management service handle through `Struct::new`.
	fn default() -> Self { Self::new() }
}

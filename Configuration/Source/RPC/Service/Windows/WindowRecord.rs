//! # LibraryMountain::RPC::Service::Windows::WindowRecord: tracked window metadata

/// One tracked window's metadata.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Struct {

	/// Stable window label (Tauri's window label / VS Code's window id).
	pub Label:String,

	/// Window title as last reported.
	pub Title:String,

	/// Whether the window is currently visible.
	pub Visible:bool,

	/// Whether the window currently holds focus.
	pub Focused:bool,
}

use serde::{Deserialize, Serialize};

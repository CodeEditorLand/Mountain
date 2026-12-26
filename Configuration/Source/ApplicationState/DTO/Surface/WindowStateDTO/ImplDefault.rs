//! # LibraryMountain::ApplicationState::DTO::Surface::WindowStateDTO::ImplDefault: ImplDefault

impl Default for Struct {

	/// The main window starts focused and active; `Close.rs` overwrites these
	/// from the live window and Tauri `Focused` events.
	fn default() -> Self {
		Self {
			IsFocused:true,

			IsActive:true,

			IsFullScreen:false,

			ZoomLevel:DefaultZoom,
		}
	}
}

use serde::{Deserialize, Serialize};

use crate::ApplicationState::DTO::Surface::WindowStateDTO::{
	Struct,
	Support::DefaultZoom::Const as DefaultZoom,
};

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

use serde::Deserialize;
use serde::Serialize;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Struct;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Support::DefaultZoom::Const as DefaultZoom;

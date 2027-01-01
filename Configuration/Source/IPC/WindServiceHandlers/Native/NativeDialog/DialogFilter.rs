//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeDialog::DialogFilter: dialog filter entry
//!
//! ## Contract
//!
//! - `DialogFilter { Name: String, Extensions: Vec<String> }`: a Tauri-shaped
//!   filter entry pairing a human-readable category name with its extension
//!   list, consumed by `tauri_plugin_dialog`'s `add_filter`.
//!
//! ## Limits
//!
//! - Plain data struct; it does not validate names or extensions and owns no
//!   behaviour.

/// One native-dialog filter category.
#[derive(Debug, Clone)]
pub struct DialogFilter {
	/// Human-readable category name shown in the dialog.
	pub Name: String,

	/// File-extension tokens accepted by the filter.
	pub Extensions: Vec<String>,
}

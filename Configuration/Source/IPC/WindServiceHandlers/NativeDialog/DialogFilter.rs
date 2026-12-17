//! # Mountain::IPC::WindServiceHandlers::NativeDialog::DialogFilter
//!
//! ## What this is
//!
//! Tauri-shaped filter entry for native open/save dialogs: a human-readable
//! category name (`"VSIX Extensions"`) with its extension list
//! (`["vsix"]`), consumed by `tauri_plugin_dialog`'s
//! `add_filter(name, &[&str])` once flattened; kept as a bare data atom so
//! both dialog variants import the same struct.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data struct.

#[derive(Debug, Clone)]
pub struct DialogFilter {
	pub Name:String,

	pub Extensions:Vec<String>,
}

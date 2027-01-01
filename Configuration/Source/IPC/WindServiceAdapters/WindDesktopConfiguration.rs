//! # LibraryMountain::IPC::WindServiceAdapters::WindDesktopConfiguration: desktop DTO
//!
//! ## Contract
//!
//! - `WindServiceAdaptersWindDesktopConfiguration`: serializable mirror of
//!   Wind's `IDesktopConfiguration` interface built by
//!   `WindServiceAdapter::ConvertToWindConfiguration` from Mountain's sandbox
//!   config, carrying window, path, level and platform fields plus files,
//!   profiles, loggers, policies and OS info.
//! - `MUST` keep the serde field names as the wire keys (mechanism: derived
//!   `Serialize` / `Deserialize` with no rename).
//!
//! ## Limits
//!
//! - Does not validate values or populate optional launch fields; the adapter
//!   leaves `files_to_diff`, `files_to_open_or_create`, `files_to_wait`,
//!   `workspace` and `policies_data` as `None` and `loggers` empty.

/// Wind desktop configuration payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindServiceAdaptersWindDesktopConfiguration {
	/// Window identifier.
	pub window_id: u32,

	/// Application root directory.
	pub app_root: String,

	/// User data directory path.
	pub user_data_path: String,

	/// Temporary directory path.
	pub temp_path: String,

	/// Log level string.
	pub log_level: String,

	/// Whether the application is packaged.
	pub is_packaged: bool,

	/// Tauri version string; the adapter copies `versions.mountain` into it.
	pub tauri_version: String,

	/// Target platform identifier.
	pub platform: String,

	/// Target CPU architecture.
	pub arch: String,

	/// Optional workspace payload.
	pub workspace: Option<serde_json::Value>,

	/// Optional files to open or create.
	pub files_to_open_or_create:
		Option<Vec<FileToOpenOrCreate::TypesFileToOpenOrCreate>>,

	/// Optional diff targets.
	pub files_to_diff: Option<Vec<FileToDiff::TypesFileToDiff>>,

	/// Optional `--wait` payload.
	pub files_to_wait: Option<FilesToWait::TypesFilesToWait>,

	/// Optional fullscreen flag.
	pub fullscreen: Option<bool>,

	/// Optional zoom level.
	pub zoom_level: Option<f64>,

	/// Optional custom-zoom flag.
	pub is_custom_zoom_level: Option<bool>,

	/// Profile-state slice.
	pub profiles: Profiles::TypesProfiles,

	/// Optional policies payload.
	pub policies_data: Option<serde_json::Value>,

	/// Registered logger entries.
	pub loggers: Vec<Logger::TypesLogger>,

	/// Optional backup directory path.
	pub backup_path: Option<String>,

	/// Optional flag disabling layout restore.
	pub disable_layout_restore: Option<bool>,

	/// OS identifier slice.
	pub os: OSInfo::TypesOSInfo,
}

use serde::{Deserialize, Serialize};

use crate::IPC::WindServiceAdapters::Types::{
	FileToDiff,
	FileToOpenOrCreate,
	FilesToWait,
	Logger,
	OSInfo,
	Profiles,
};

//! # LibraryMountain::IPC::WindServiceAdapters::WindFileService: file service adapter
//!
//! ## Contract
//!
//! - `new(reader:Arc<dyn Reader::ContractReader>, writer:Arc<dyn
//!   Writer::ContractWriter>) -> Self`: stores the injected
//!   `Common::FileSystem::Reader` and `Common::FileSystem::Writer` providers.
//! - `ReadFile(path:String) -> Result<Vec<u8>, String>`: reads the file bytes.
//! - `WriteFile(path:String, content:Vec<u8>) -> Result<(), String>`: writes
//!   with `Create = true` and `Overwrite = true`.
//! - `StatFile(path:String) -> Result<serde_json::Value, String>`: serializes
//!   the provider's stat result as JSON.
//! - Refuses provider failures as `Err(String)` (mechanism: `Result` /
//!   `map_err`).
//!
//! ## Limits
//!
//! - Does not resolve relative paths or validate the path encoding.
//! - `WriteFile` does not expose the create and overwrite flags and does not
//!   guarantee parent directories exist.

pub mod New;

pub mod ReadFile;

pub mod WriteFile;

pub mod StatFile;

/// Wind-shaped file service backed by reader and writer providers.
pub struct WindServiceAdaptersWindFileService {
	/// Reader provider used by `ReadFile` and `StatFile`.
	pub(in crate::IPC::WindServiceAdapters) reader:
		Arc<dyn Reader::ContractReader>,

	/// Writer provider used by `WriteFile`.
	pub(in crate::IPC::WindServiceAdapters) writer:
		Arc<dyn Writer::ContractWriter>,
}

use std::{path::PathBuf, sync::Arc};

use Common::{
	Error::Common as Error_Common,
	FileSystem::{Reader, Writer},
};
use serde_json::json;

//! # Mountain::IPC::WindServiceAdapters::WindFileService: file service adapter
//!
//! ## Contract
//!
//! - `new(reader:Arc<dyn Reader::Trait>, writer:Arc<dyn Writer::Trait>) ->
//!   Self`: stores the injected `Common::FileSystem::Reader` and
//!   `Common::FileSystem::Writer` providers.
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

use std::{path::PathBuf, sync::Arc};

use Common::{
	Error::Common as Error_Common,
	FileSystem::{Reader, Writer},
};
use serde_json::json;

/// Wind-shaped file service backed by reader and writer providers.
pub struct Struct {
	/// Reader provider used by `ReadFile` and `StatFile`.
	pub(super) reader:Arc<dyn Reader::Trait>,

	/// Writer provider used by `WriteFile`.
	pub(super) writer:Arc<dyn Writer::Trait>,
}

impl Struct {
	/// Creates a file service over `reader` and `writer`.
	pub fn new(
		reader:Arc<dyn Reader::Trait>,

		writer:Arc<dyn Writer::Trait>,
	) -> Self {
		Self { reader, writer }
	}

	/// Reads the bytes of the file at `path`.
	///
	/// # Errors
	///
	/// Returns the reader's error stringified when the read fails.
	pub async fn ReadFile(&self, path:String) -> Result<Vec<u8>, String> {
		M!(self.reader
			.ReadFile(&PathBuf::from(path))
			.await
			|> Text)
	}

	/// Writes `content` to `path`, creating or overwriting the file.
	///
	/// # Errors
	///
	/// Returns the writer's error stringified when the write fails.
	pub async fn WriteFile(
		&self,

		path:String,

		content:Vec<u8>,
	) -> Result<(), String> {
		self.writer
			.WriteFile(&PathBuf::from(path), content, true, true)
			.await
			.map_err(|e:Error_Common::Enum| e.to_string())
	}

	/// Returns the stat result for `path` as JSON.
	///
	/// # Errors
	///
	/// Returns the reader's error stringified when the stat fails.
	pub async fn StatFile(
		&self,

		path:String,
	) -> Result<serde_json::Value, String> {
		let stat_dto = self
			.reader
			.StatFile(&PathBuf::from(path))
			.await
			.map_err(|e:Error_Common::Enum| e.to_string())?;

		Ok(json!(stat_dto))
	}
}

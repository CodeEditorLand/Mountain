//! Wind-shaped file service: read / write / stat over the
//! injected `FileSystemReader` / `FileSystemWriter` traits.

use std::{path::PathBuf, sync::Arc};

use CommonLibrary::{
	Error::Common,
	FileSystem::{
		Reader,
		Writer,
	},
};
use serde_json::json;

pub struct Struct {
	pub(super) reader:Arc<dyn Reader::Trait>,

	pub(super) writer:Arc<dyn Writer::Trait>,
}

impl Struct {
	pub fn new(
		reader:Arc<dyn Reader::Trait>,

		writer:Arc<dyn Writer::Trait>,
	) -> Self {
		Self { reader, writer }
	}

	pub async fn read_file(&self, path:String) -> Result<Vec<u8>, String> {
		self.reader
			.ReadFile(&PathBuf::from(path))
			.await
			.map_err(|e| e.to_string())
	}

	pub async fn write_file(
		&self,

		path:String,

		content:Vec<u8>,
	) -> Result<(), String> {
		self.writer
			.WriteFile(&PathBuf::from(path), content, true, true)
			.await
			.map_err(|e:Common::Enum| e.to_string())
	}

	pub async fn stat_file(
		&self,

		path:String,
	) -> Result<serde_json::Value, String> {
		let stat_dto = self
			.reader
			.StatFile(&PathBuf::from(path))
			.await
			.map_err(|e:Common::Enum| e.to_string())?;

		Ok(json!(stat_dto))
	}
}

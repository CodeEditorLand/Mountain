//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Read::StatJSON: converts a `Stat::DTOStat` into the `{is_directory, is_file, mtime, size, type}` JSON shape the generic `fs.stat` handlers return

/// Converts a `Stat::DTOStat` into the `{is_directory, is_file, mtime, size,
/// type}` JSON shape the generic `fs.stat` handlers return.
pub fn Fn(Info: &Stat::DTOStat) -> Value {
	let Bits = Type::Bits::BitsRecordRow::New(Info.FileType);

	json!({
		"is_directory": Bits.IsDirectory(),
		"is_file": Bits.IsFile(),
		"mtime": Info.ModificationTime,
		"size": Info.Size,
		"type": match Bits.IsDirectory() { true => 2, false => 1 },
	})
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};

use crate::Environment::Workspace::FileSystemProvider::Registry::{
	self,
	Registration,
};

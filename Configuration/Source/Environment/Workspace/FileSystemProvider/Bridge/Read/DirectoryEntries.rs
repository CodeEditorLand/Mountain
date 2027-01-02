//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Read::DirectoryEntries: converts a `fs.readdir` reply into `(Name, FileTypeBits)` pairs

/// Converts a `fs.readdir` reply into `(Name, FileTypeBits)` pairs.
///
/// # Errors
///
/// Returns `Err` when the reply is not an array of `[name, type]` pairs or
/// `{name, type}` objects.
pub fn Fn(Reply: &Value) -> Result<Vec<(String, u8)>, String> {
	let Items = Reply
		.as_array()
		.ok_or_else(|| "provider returned a non-array listing".to_string())?;

	let mut Entries = Vec::with_capacity(Items.len());

	for Item in Items {
		match Item {
			Value::Array(Pair) if Pair.len() >= 2 => {
				let Name = Pair[0]
					.as_str()
					.ok_or_else(|| "entry name is not a string".to_string())?
					.to_string();

				Entries.push((Name, Pair[1].as_u64().unwrap_or(0) as u8));
			},

			Value::Object(Object) => {
				let FileType =
					Object.get("type").and_then(Value::as_u64).unwrap_or(0)
						as u8;

				Entries.push((
					Object
						.get("name")
						.and_then(Value::as_str)
						.ok_or_else(|| "entry object has no name".to_string())?
						.to_string(),
					FileType,
				));
			},

			_ => {
				return Err("unrecognised entry shape".to_string());
			},
		}
	}

	Ok(Entries)
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};

use crate::Environment::Workspace::FileSystemProvider::Registry::{
	self,
	Registration,
};

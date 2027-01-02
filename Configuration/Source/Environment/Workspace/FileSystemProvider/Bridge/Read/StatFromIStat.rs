//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Read::StatFromIStat: converts an ext-host `IStat` reply into the Common `Stat::DTOStat` DTO

/// Converts an ext-host `IStat` reply into the Common `Stat::DTOStat` DTO.
///
/// # Errors
///
/// Returns `Err` when the reply is not an object.
pub fn Fn(Reply: &Value) -> Result<Stat::DTOStat, String> {
	let Object = Reply
		.as_object()
		.ok_or_else(|| "provider returned a non-object stat".to_string())?;

	let Number = |Key: &str| -> u64 {
		Object.get(Key).and_then(Value::as_u64).unwrap_or(0)
	};

	Ok(Stat::DTOStat {
		CreationTime: Number("ctime"),

		FileType: Number("type") as u8,

		ModificationTime: Number("mtime"),

		Permissions: Object
			.get("permissions")
			.and_then(Value::as_u64)
			.map(|Permission| Permission as u32),

		Size: Number("size"),
	})
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};

use crate::Environment::Workspace::FileSystemProvider::Registry::{
	self,
	Registration,
};

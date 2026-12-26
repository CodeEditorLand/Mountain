//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::Data::FileDataOf: leaf

/// Reads the file descriptor of one data-transfer item.
pub(crate) fn Fn(Item:&Value) -> Option<(String, Vec<u8>)> {

	let File = Item.get("fileData")?;

	let Object = File.as_object()?;

	Some((
		Object
			.get("id")
			.or_else(|| Object.get("dataId"))
			.and_then(Value::as_str)
			.filter(|Text| !Text.is_empty())?
			.to_string(),

		Object
			.get("data")
			.or_else(|| Object.get("bytes"))
			.or_else(|| Object.get("buffer"))
			.and_then(BytesOf)?,
	))
}

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};

use serde_json::Value;

use super::BytesOf::Fn as BytesOf;

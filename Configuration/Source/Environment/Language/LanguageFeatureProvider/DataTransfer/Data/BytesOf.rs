//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::Data::BytesOf: leaf

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;

use self::Fn as BytesOf;
/// Decodes a `data`/`bytes` field into raw bytes.
pub(in crate::Environment::Language::LanguageFeatureProvider::DataTransfer) fn Fn(Value:&Value) -> Option<Vec<u8>> {
	match Value {
		Value::String(Text) => Some(STANDARD.decode(Text).ok()?),

		Value::Array(Items) => {
			let mut Bytes = Vec::with_capacity(Items.len());

			for Item in Items {
				let Byte = Item.as_u64()?;

				Bytes.push(u8::try_from(Byte).ok()?);
			}

			Some(Bytes)
		},

		Value::Object(Object) => {
			Object
				.get("buffer")
				.or_else(|| Object.get("data"))
				.or_else(|| Object.get("bytes"))
				.and_then(BytesOf)
		},

		_ => None,
	}
}

//! # LibraryMountain::Environment::Transport::StorageProvider::Sealing::DecodeBinaryValue: decodes the JSON representation of a binary value: a base64 string, a `{ "$land.binary": <base64> }` envelope, or a byte array

/// Decodes the JSON representation of a binary value: a base64 string, a
/// `{ "$land.binary": <base64> }` envelope, or a byte array. Returns `None`
/// for any other shape.
pub(crate) fn Fn(Value: &Value) -> Option<Vec<u8>> {
	match Value {
		Value::String(Encoded) => B64.decode(Encoded).ok(),

		Value::Array(Items) => {
			let mut Bytes = Vec::with_capacity(Items.len());

			for Item in Items {
				let Byte = Item.as_u64()?;

				if Byte > u64::from(u8::MAX) {
					return None;
				}

				Bytes.push(Byte as u8);
			}

			Some(Bytes)
		},

		Value::Object(Object) => {
			Object
				.get("$land.binary")
				.and_then(Value::as_str)
				.and_then(|Encoded| B64.decode(Encoded).ok())
		},

		_ => None,
	}
}

use std::{
	io::{Read, Write},
	path::PathBuf,
	sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicBool, AtomicU64, Ordering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};
use async_trait::async_trait;
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use serde_json::{Value, json};
use tauri::Emitter;
use tokio::fs;

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::dev_log;

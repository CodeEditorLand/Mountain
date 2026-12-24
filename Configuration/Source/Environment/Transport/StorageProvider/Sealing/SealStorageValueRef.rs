//! # LibraryMountain::Environment::Transport::StorageProvider::Sealing::SealStorageValueRef: leaf

use std::{
	collections::{HashMap, HashSet},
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
use bbtree::BBTreeMap;
use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Storage,
	Storage::Provider::Trait as _,
};
use async_trait::async_trait;
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use serde_json::{Value, json};
use tauri::Emitter;
use tokio::fs;
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

use super::super::Constants::Envelope::EncryptedEnvelopeField::Const as EncryptedEnvelopeField;
use super::super::Validation::IsSensitiveKey::Fn as IsSensitiveKey;
/// Seals a borrowed value for a sensitive key into a
/// `{ "$land.encrypted": <base64> }` envelope. Non-sensitive keys and sealing
/// failures keep the plain value.
pub(in crate::Environment::Transport::StorageProvider) async fn Fn(Key:&str, Value:&Value) -> Value {
	if !IsSensitiveKey(Key) {
		return Value.clone();
	}

	let Plaintext = match serde_json::to_string(Value) {
		Ok(Text) => Text,

		Err(Error) => {
			dev_log!(
				"storage",
				"warn: [StorageProvider] failed to serialise sensitive value \
				 for key '{}'; storing plain: {}",
				Key,
				Error
			);

			return Value.clone();
		},
	};

	match crate::IPC::WindServiceHandlers::Shared::Encryption::Encrypt::Fn(vec![json!(
		Plaintext
	)])
	.await
	{
		Ok(Sealed) => {
			match Sealed.as_str() {
				Some(Ciphertext) if !Ciphertext.is_empty() => {
					let mut Envelope = serde_json::Map::new();

					Envelope.insert(
						EncryptedEnvelopeField.to_string(),
						Value::String(Ciphertext.to_string()),
					);

					Value::Object(Envelope)
				},

				_ => Value.clone(),
			}
		},

		Err(Error) => {
			dev_log!(
				"storage",
				"warn: [StorageProvider] encryption unavailable for key '{}'; \
				 storing plain: {}",
				Key,
				Error
			);

			Value.clone()
		},
	}
}

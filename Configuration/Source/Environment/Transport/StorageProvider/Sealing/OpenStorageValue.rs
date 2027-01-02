//! # LibraryMountain::Environment::Transport::StorageProvider::Sealing::OpenStorageValue: opens a sealed value envelope for a sensitive key, returning the plain JSON value

/// Opens a sealed value envelope for a sensitive key, returning the plain JSON
/// value. A non-sensitive key or a value that is not an envelope is returned
/// unchanged; an envelope that cannot be opened returns `None` so ciphertext
/// is never handed to a caller.
pub(crate) async fn Fn(Key: &str, Stored: &Value) -> Option<Value> {
	if !IsSensitiveKey(Key) {
		return Some(Stored.clone());
	}

	let Ciphertext = match Stored.get(EncryptedEnvelopeField) {
		Some(Value::String(Ciphertext)) => Ciphertext.clone(),

		_ => return Some(Stored.clone()),
	};

	match crate::IPC::WindServiceHandlers::Shared::Encryption::Decrypt::Fn(
		vec![json!(Ciphertext)],
	)
	.await
	{
		Ok(Plain) => {
			match Plain.as_str() {
				Some(Text) if !Text.is_empty() => {
					let Limit = Hosted::Boundary::Limit::Default();

					match Hosted::Boundary::Decode::Fn(Text, &Limit) {
						Ok(Value) => Some(Value),

						Err(Error) => {
							dev_log!(
								"storage",
								"warn: [StorageProvider] sealed value did not \
								 decode as JSON; omitting: {}",
								Error.Message
							);

							None
						},
					}
				},

				_ => {
					dev_log!(
						"storage",
						"warn: [StorageProvider] sealed value could not be \
						 opened; omitting"
					);

					None
				},
			}
		},

		Err(Error) => {
			dev_log!(
				"storage",
				"warn: [StorageProvider] decryption unavailable; omitting \
				 sealed value: {}",
				Error
			);

			None
		},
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

use super::super::{
	super::super::{MountainEnvironment::MountainEnvironment, Utility},
	Constants::Envelope::EncryptedEnvelopeField::Const as EncryptedEnvelopeField,
	Validation::IsSensitiveKey::Fn as IsSensitiveKey,
};
use crate::dev_log;

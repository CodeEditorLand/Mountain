//! # LibraryMountain::Environment::Transport::StorageProvider::Compression::CompressStoredValue: leaf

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

use super::super::Constants::Limits::CompressionThresholdBytes::Const as CompressionThresholdBytes;
use super::super::Constants::Envelope::CompressedEnvelopeField::Const as CompressedEnvelopeField;
use super::super::Constants::Envelope::CompressionVersionField::Const as CompressionVersionField;
use super::super::Constants::Envelope::CompressionVersion::Const as CompressionVersion;
use super::super::Constants::Envelope::ExpiryEnvelopeField::Const as ExpiryEnvelopeField;
/// Compresses `Stored` into a gzip envelope when its encoded JSON is at least
/// `CompressionThresholdBytes` and gzip shrinks it. Values already wrapped in
/// a compression or expiry envelope are returned unchanged.
pub(in crate::Environment::Transport::StorageProvider) fn Fn(Stored:&Value) -> Value {
	if Stored.get(CompressedEnvelopeField).is_some()
		|| Stored.get(ExpiryEnvelopeField).is_some()
	{
		return Stored.clone();
	}

	let Plaintext = match serde_json::to_vec(Stored) {
		Ok(Bytes) => Bytes,

		Err(_) => return Stored.clone(),
	};

	if Plaintext.len() < CompressionThresholdBytes {
		return Stored.clone();
	}

	let mut Encoder = GzEncoder::new(Vec::new(), Compression::default());

	if Encoder.write_all(&Plaintext).is_err() {
		return Stored.clone();
	}

	let Compressed = match Encoder.finish() {
		Ok(Bytes) => Bytes,

		Err(_) => return Stored.clone(),
	};

	if Compressed.len() >= Plaintext.len() {
		return Stored.clone();
	}

	let mut Envelope = serde_json::Map::new();

	Envelope.insert(
		CompressedEnvelopeField.to_string(),
		Value::String(B64.encode(&Compressed)),
	);

	Envelope
		.insert(CompressionVersionField.to_string(), json!(CompressionVersion));

	Value::Object(Envelope)
}

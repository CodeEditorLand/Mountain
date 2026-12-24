//! # LibraryMountain::Environment::Transport::StorageProvider::Compression::DecompressStoredValue: leaf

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

use super::super::Constants::Envelope::CompressedEnvelopeField::Const as CompressedEnvelopeField;
use super::super::Constants::Envelope::CompressionVersionField::Const as CompressionVersionField;
use super::super::Constants::Envelope::CompressionVersion::Const as CompressionVersion;
/// Opens a gzip compression envelope. Returns `Some` for a value that is not
/// a compression envelope, and `None` when the envelope is unreadable or
/// written by a newer version.
pub(in crate::Environment::Transport::StorageProvider) fn Fn(Stored:&Value) -> Option<Value> {
	let Encoded = match Stored.get(CompressedEnvelopeField) {
		Some(Value::String(Encoded)) => Encoded,

		_ => return Some(Stored.clone()),
	};

	let Version = Stored
		.get(CompressionVersionField)
		.and_then(Value::as_u64)
		.unwrap_or(0);

	if Version > CompressionVersion {
		return None;
	}

	let Compressed = B64.decode(Encoded).ok()?;

	let mut Decoder = GzDecoder::new(Compressed.as_slice());

	let mut Plaintext = Vec::new();

	Decoder.read_to_end(&mut Plaintext).ok()?;

	serde_json::from_slice(&Plaintext).ok()
}

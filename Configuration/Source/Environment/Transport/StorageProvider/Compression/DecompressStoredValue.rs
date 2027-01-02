//! # LibraryMountain::Environment::Transport::StorageProvider::Compression::DecompressStoredValue: opens a gzip compression envelope

/// Opens a gzip compression envelope. Returns `Some` for a value that is not
/// a compression envelope, and `None` when the envelope is unreadable or
/// written by a newer version.
pub(crate) fn Fn(Stored: &Value) -> Option<Value> {
	let Encoded = match Stored.get(CompressedEnvelopeField) {
		Some(Value::String(Encoded)) => Encoded,

		_ => return Some(Stored.clone()),
	};

	if Stored.get(CompressionVersionField).and_then(Value::as_u64).unwrap_or(0)
		> CompressionVersion
	{
		return None;
	}

	let Compressed = B64.decode(Encoded).ok()?;

	let mut Decoder = GzDecoder::new(Compressed.as_slice());

	let mut Plaintext = Vec::new();

	Decoder.read_to_end(&mut Plaintext).ok()?;

	let Text = std::str::from_utf8(&Plaintext).ok()?;

	Hosted::Boundary::Decode::Fn(Text, &Hosted::Boundary::Limit::Default()).ok()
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
	Constants::Envelope::{
		CompressedEnvelopeField::Const as CompressedEnvelopeField,
		CompressionVersion::Const as CompressionVersion,
		CompressionVersionField::Const as CompressionVersionField,
	},
};
use crate::dev_log;

//! # LibraryMountain::Environment::Transport::StorageProvider::Sealing::OpenStorageEntry: opens one stored entry end to end: expiry check, decompression, then decryption

/// Opens one stored entry end to end: expiry check, decompression, then
/// decryption. Expired and unreadable entries are distinguished so callers
/// can lazily drop the former and silently omit the latter.
pub(crate) async fn Fn(Key: &str, Stored: &Value, NowMs: u64) -> OpenOutcome {
	let mut Current = Stored.clone();

	if Current.get(ExpiryEnvelopeField).is_some() {
		if (match Current.get(ExpiryEnvelopeField).and_then(Value::as_u64) {
			Some(ExpiresAt) => ExpiresAt,

			None => return OpenOutcome::Omitted,
		}) <= NowMs
		{
			return OpenOutcome::Expired;
		}

		let Inner = Current.get(ExpiryValueField).cloned();

		match Inner {
			Some(Inner) => Current = Inner,

			None => return OpenOutcome::Omitted,
		}
	}

	let Decompressed = DecompressStoredValue(&Current);

	match Decompressed {
		Some(Decompressed) => Current = Decompressed,

		None => return OpenOutcome::Omitted,
	}

	match OpenStorageValue(Key, &Current).await {
		Some(Value) => OpenOutcome::Value(Value),

		None => OpenOutcome::Omitted,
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

use super::{
	super::{
		super::super::{MountainEnvironment::MountainEnvironment, Utility},
		Compression::{
			DecompressStoredValue::Fn as DecompressStoredValue,
			OpenOutcome::CompressionOpenOutcome as OpenOutcome,
		},
		Constants::Envelope::{
			ExpiryEnvelopeField::Const as ExpiryEnvelopeField,
			ExpiryValueField::Const as ExpiryValueField,
		},
	},
	OpenStorageValue::Fn as OpenStorageValue,
};
use crate::dev_log;

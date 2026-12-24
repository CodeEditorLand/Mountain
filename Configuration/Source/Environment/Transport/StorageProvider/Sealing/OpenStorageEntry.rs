//! # LibraryMountain::Environment::Transport::StorageProvider::Sealing::OpenStorageEntry: leaf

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

use super::super::Constants::Envelope::ExpiryEnvelopeField::Const as ExpiryEnvelopeField;
use super::super::Constants::Envelope::ExpiryValueField::Const as ExpiryValueField;
use super::super::Compression::DecompressStoredValue::Fn as DecompressStoredValue;
use super::super::Compression::OpenOutcome::Enum as OpenOutcome;
use super::OpenStorageValue::Fn as OpenStorageValue;
/// Opens one stored entry end to end: expiry check, decompression, then
/// decryption. Expired and unreadable entries are distinguished so callers
/// can lazily drop the former and silently omit the latter.
pub(in crate::Environment::Transport::StorageProvider) async fn Fn(Key:&str, Stored:&Value, NowMs:u64) -> OpenOutcome {
	let mut Current = Stored.clone();

	if Current.get(ExpiryEnvelopeField).is_some() {
		let ExpiresAt =
			match Current.get(ExpiryEnvelopeField).and_then(Value::as_u64) {
				Some(ExpiresAt) => ExpiresAt,

				None => return OpenOutcome::Omitted,
			};

		if ExpiresAt <= NowMs {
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

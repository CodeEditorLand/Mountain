//! # LibraryMountain::Environment::Transport::StorageProvider::Sealing::PrepareStoredValue: prepares a caller value for storage: seals sensitive keys, compresses large values and wraps the result in an expiry envelope when requested

/// Prepares a caller value for storage: seals sensitive keys, compresses large
/// values and wraps the result in an expiry envelope when requested.
pub(crate) async fn Fn(
	Key: &str,

	Value: &Value,

	ExpiresAt: Option<u64>,
) -> Value {
	let Sealed = SealStorageValueRef(Key, Value).await;

	WrapStoredValueWithExpiry(CompressStoredValue(&Sealed), ExpiresAt)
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
			CompressStoredValue::Fn as CompressStoredValue,
			WrapStoredValueWithExpiry::Fn as WrapStoredValueWithExpiry,
		},
	},
	SealStorageValueRef::Fn as SealStorageValueRef,
};
use crate::dev_log;

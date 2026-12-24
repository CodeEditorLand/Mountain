//! # LibraryMountain::Environment::Transport::StorageProvider::Sealing::PrepareStoredValue: leaf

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

use super::super::Compression::CompressStoredValue::Fn as CompressStoredValue;
use super::super::Compression::WrapStoredValueWithExpiry::Fn as WrapStoredValueWithExpiry;
use super::SealStorageValueRef::Fn as SealStorageValueRef;
/// Prepares a caller value for storage: seals sensitive keys, compresses large
/// values and wraps the result in an expiry envelope when requested.
pub(in crate::Environment::Transport::StorageProvider) async fn Fn(
	Key:&str,

	Value:&Value,

	ExpiresAt:Option<u64>,
) -> Value {
	let Sealed = SealStorageValueRef(Key, Value).await;

	let Compressed = CompressStoredValue(&Sealed);

	WrapStoredValueWithExpiry(Compressed, ExpiresAt)
}

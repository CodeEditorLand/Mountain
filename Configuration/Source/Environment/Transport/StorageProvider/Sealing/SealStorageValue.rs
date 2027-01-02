//! # LibraryMountain::Environment::Transport::StorageProvider::Sealing::SealStorageValue: seals an owned value for a sensitive key; wrapper around `SealStorageValueRef` for callers that already own the value

/// Seals an owned value for a sensitive key; wrapper around
/// `SealStorageValueRef` for callers that already own the value.
pub(crate) async fn Fn(Key: &str, Value: Value) -> Value {
	SealStorageValueRef(Key, &Value).await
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
	super::super::super::{MountainEnvironment::MountainEnvironment, Utility},
	SealStorageValueRef::Fn as SealStorageValueRef,
};
use crate::dev_log;

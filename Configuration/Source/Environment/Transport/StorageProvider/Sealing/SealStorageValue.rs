//! # LibraryMountain::Environment::Transport::StorageProvider::Sealing::SealStorageValue: leaf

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

use super::SealStorageValueRef::Fn as SealStorageValueRef;
/// Seals an owned value for a sensitive key; wrapper around
/// `SealStorageValueRef` for callers that already own the value.
pub(in crate::Environment::Transport::StorageProvider) async fn Fn(Key:&str, Value:Value) -> Value {
	SealStorageValueRef(Key, &Value).await
}

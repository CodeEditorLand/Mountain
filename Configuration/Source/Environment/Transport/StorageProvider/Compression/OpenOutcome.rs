//! # LibraryMountain::Environment::Transport::StorageProvider::Compression::OpenOutcome: result of opening one stored entry

/// Result of opening one stored entry.
pub(crate) enum CompressionOpenOutcome {
	/// The entry is readable; the value is unsealed and decompressed.
	Value(Value),

	/// The entry's TTL elapsed; the caller may drop it.
	Expired,

	/// The entry is unreadable (bad envelope or ciphertext); callers omit it.
	Omitted,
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

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::dev_log;

//! # LibraryMountain::Environment::Transport::StorageProvider::Compression::EncodedSize: returns the encoded JSON size of `Value` in bytes, or 0 when it cannot be serialised

/// Returns the encoded JSON size of `Value` in bytes, or 0 when it cannot be
/// serialised.
pub(crate) fn Fn(Value: &Value) -> usize {
	let mut Counter = CountingWriter(0);

	match serde_json::to_writer(&mut Counter, Value) {
		Ok(()) => Counter.0,

		Err(_) => 0,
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

use super::super::{
	super::super::{MountainEnvironment::MountainEnvironment, Utility},
	Debouncer::CountingWriter::DebouncerCountingWriter as CountingWriter,
};
use crate::dev_log;

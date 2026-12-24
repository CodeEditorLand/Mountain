//! # LibraryMountain::Environment::Transport::StorageProvider::Compression::EncodedSize: leaf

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

use super::super::Debouncer::CountingWriter::Struct as CountingWriter;
/// Returns the encoded JSON size of `Value` in bytes, or 0 when it cannot be
/// serialised.
pub(in crate::Environment::Transport::StorageProvider) fn Fn(Value:&Value) -> usize {
	let mut Counter = CountingWriter(0);

	match serde_json::to_writer(&mut Counter, Value) {
		Ok(()) => Counter.0,

		Err(_) => 0,
	}
}

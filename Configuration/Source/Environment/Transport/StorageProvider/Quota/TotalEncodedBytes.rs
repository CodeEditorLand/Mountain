//! # LibraryMountain::Environment::Transport::StorageProvider::Quota::TotalEncodedBytes: leaf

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

use super::super::Compression::EncodedSize::Fn as EncodedSize;
use super::super::Validation::IsReservedKey::Fn as IsReservedKey;
/// Returns the encoded size of one whole scope map, including key bytes.
pub(in crate::Environment::Transport::StorageProvider) fn Fn(Map:&BBTreeMap<String, Value>) -> usize {
	let mut Total = 0usize;

	let _ = Map.scan::<String, ()>(.., |Key, Value| {
		if !IsReservedKey(Key) {
			Total = Total
				.saturating_add(Key.len())
				.saturating_add(EncodedSize(Value));
		}

		std::ops::ControlFlow::Continue(())
	});

	Total
}

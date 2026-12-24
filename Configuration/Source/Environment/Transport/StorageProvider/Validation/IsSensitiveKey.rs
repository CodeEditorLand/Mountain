//! # LibraryMountain::Environment::Transport::StorageProvider::Validation::IsSensitiveKey: leaf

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

use super::super::Constants::Envelope::SensitiveKeyMarkers::Const as SensitiveKeyMarkers;
/// Returns whether `Key` names a sensitive value that must be sealed at rest.
pub(in crate::Environment::Transport::StorageProvider) fn Fn(Key:&str) -> bool {
	let Lower = Key.to_ascii_lowercase();

	SensitiveKeyMarkers.iter().any(|Marker| Lower.contains(Marker))
}

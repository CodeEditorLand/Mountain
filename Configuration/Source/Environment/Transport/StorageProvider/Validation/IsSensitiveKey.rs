//! # LibraryMountain::Environment::Transport::StorageProvider::Validation::IsSensitiveKey: returns whether `Key` names a sensitive value that must be sealed at rest

/// Returns whether `Key` names a sensitive value that must be sealed at rest.
pub(crate) fn Fn(Key: &str) -> bool {
	let Lower = Key.to_ascii_lowercase();

	SensitiveKeyMarkers.iter().any(|Marker| Lower.contains(*Marker))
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
	Constants::Envelope::SensitiveKeyMarkers::Const as SensitiveKeyMarkers,
};
use crate::dev_log;

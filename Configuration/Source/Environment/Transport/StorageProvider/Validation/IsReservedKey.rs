//! # LibraryMountain::Environment::Transport::StorageProvider::Validation::IsReservedKey: returns whether `Key` is reserved provider metadata

/// Returns whether `Key` is reserved provider metadata.
pub(crate) fn Fn(Key: &str) -> bool { Key.starts_with(ReservedPrefix) }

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
	Constants::Envelope::ReservedPrefix::Const as ReservedPrefix,
};
use crate::dev_log;

//! # LibraryMountain::Environment::Transport::StorageProvider::Constants::Envelope::SensitiveKeyMarkers: leaf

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
use crate::Environment::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;
/// Substrings that mark a storage key as sensitive. Matching is
/// case-insensitive and intentionally conservative; non-sensitive keys keep
/// plain JSON on disk.
pub(in crate::Environment::Transport::StorageProvider) const Const:&[&str] = &[
	"secret",
	"password",
	"passwd",
	"token",
	"credential",
	"api_key",
	"apikey",
	"api-key",
	"private_key",
	"privatekey",
	"access_key",
	"accesskey",
	"authorization",
];

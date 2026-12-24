//! # LibraryMountain::Environment::Transport::StorageProvider::Constants::Envelope::EncryptedEnvelopeField: leaf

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
/// Field name of the sealed-value envelope stored for sensitive keys.
pub(in crate::Environment::Transport::StorageProvider) const Const:&str = "$land.encrypted";

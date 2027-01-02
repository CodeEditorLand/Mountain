//! # LibraryMountain::Environment::Transport::StorageProvider::Constants::Envelope::ExpiryEnvelopeField: field name of the absolute expiry timestamp (unix milliseconds)

/// Field name of the absolute expiry timestamp (unix milliseconds).
pub(crate) const Const: &str = "$land.expiresAt";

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

use crate::{
	Environment::{MountainEnvironment::MountainEnvironment, Utility},
	dev_log,
};

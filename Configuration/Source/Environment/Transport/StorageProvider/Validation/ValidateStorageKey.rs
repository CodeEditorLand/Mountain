//! # LibraryMountain::Environment::Transport::StorageProvider::Validation::ValidateStorageKey: validates a caller-supplied key

/// Validates a caller-supplied key. Empty, overlong and reserved keys are
/// refused.
pub(crate) fn Fn(Key: &str) -> Result<(), Error_Common::ErrorCommon> {
	if Key.is_empty() {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "Key".into(),
			Reason: "Key cannot be empty".into(),
		});
	}

	if Key.len() > MaximumKeyBytes {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "Key".into(),
			Reason: "Key length exceeds maximum allowed length of 1024 \
			        characters"
				.into(),
		});
	}

	if IsReservedKey(Key) {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "Key".into(),
			Reason: format!(
				"Key prefix '{}' is reserved for storage metadata",
				ReservedPrefix
			),
		});
	}

	Ok(())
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

use super::{
	super::{
		super::super::{MountainEnvironment::MountainEnvironment, Utility},
		Constants::{
			Envelope::ReservedPrefix::Const as ReservedPrefix,
			Limits::MaximumKeyBytes::Const as MaximumKeyBytes,
		},
	},
	IsReservedKey::Fn as IsReservedKey,
};
use crate::dev_log;

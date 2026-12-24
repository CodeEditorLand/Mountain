//! # LibraryMountain::Environment::Transport::StorageProvider::Validation::ValidateStorageKey: leaf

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

use super::super::Constants::Limits::MaximumKeyBytes::Const as MaximumKeyBytes;
use super::super::Constants::Envelope::ReservedPrefix::Const as ReservedPrefix;
use super::IsReservedKey::Fn as IsReservedKey;
/// Validates a caller-supplied key. Empty, overlong and reserved keys are
/// refused.
pub(in crate::Environment::Transport::StorageProvider) fn Fn(Key:&str) -> Result<(), Error_Common::Enum> {
	if Key.is_empty() {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Key".into(),
			Reason:"Key cannot be empty".into(),
		});
	}

	if Key.len() > MaximumKeyBytes {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Key".into(),
			Reason:"Key length exceeds maximum allowed length of 1024 \
			        characters"
				.into(),
		});
	}

	if IsReservedKey(Key) {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Key".into(),
			Reason:format!(
				"Key prefix '{}' is reserved for storage metadata",
				ReservedPrefix
			),
		});
	}

	Ok(())
}

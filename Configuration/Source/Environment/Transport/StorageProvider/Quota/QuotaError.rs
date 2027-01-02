//! # LibraryMountain::Environment::Transport::StorageProvider::Quota::QuotaError: builds the quota error for a refused write

/// Builds the quota error for a refused write.
pub(crate) fn Fn(
	ArgumentName: &str,

	Reason: String,
) -> Error_Common::ErrorCommon {
	Error_Common::ErrorCommon::InvalidArgument {
		ArgumentName: ArgumentName.to_string(),

		Reason,
	}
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

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::dev_log;

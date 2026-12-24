//! # LibraryMountain::Environment::Transport::StorageProvider::Quota::CheckSingleWriteQuota: leaf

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

use super::super::Constants::Limits::MaximumScopeBytes::Const as MaximumScopeBytes;
use super::super::Constants::Limits::MaximumExtensionBytes::Const as MaximumExtensionBytes;
use super::super::Compression::EncodedSize::Fn as EncodedSize;
use super::super::Validation::OwnerOfKey::Fn as OwnerOfKey;
use super::OwnerEncodedBytes::Fn as OwnerEncodedBytes;
use super::TotalEncodedBytes::Fn as TotalEncodedBytes;
use super::QuotaError::Fn as QuotaError;
/// Checks the scope and per-owner quotas for a single projected write against
/// the live map. `StoredValue` is the already-prepared value; `None` means a
/// deletion, which is always allowed.
pub(in crate::Environment::Transport::StorageProvider) fn Fn(
	Map:&BBTreeMap<String, Value>,

	Key:&str,

	StoredValue:Option<&Value>,

	ArgumentName:&str,
) -> Result<(), Error_Common::Enum> {
	let Some(StoredValue) = StoredValue else {
		return Ok(());
	};

	let ExistingBytes = Map
		.read(Key, |StoredKey, Stored| {
			StoredKey.len().saturating_add(EncodedSize(Stored))
		})
		.unwrap_or(0);

	let NewBytes = Key.len().saturating_add(EncodedSize(StoredValue));

	let Projected = TotalEncodedBytes(Map)
		.saturating_sub(ExistingBytes)
		.saturating_add(NewBytes);

	if Projected > MaximumScopeBytes {
		return Err(QuotaError(
			ArgumentName,
			format!(
				"Storage quota exceeded: {} bytes would exceed the {} byte \
				 scope limit",
				Projected, MaximumScopeBytes
			),
		));
	}

	let Owner = OwnerOfKey(Key);

	let OwnerProjected = OwnerEncodedBytes(Map, Owner)
		.saturating_sub(ExistingBytes)
		.saturating_add(NewBytes);

	if OwnerProjected > MaximumExtensionBytes {
		return Err(QuotaError(
			ArgumentName,
			format!(
				"Extension storage quota exceeded for '{}': {} bytes would \
				 exceed the {} byte per-extension limit",
				Owner, OwnerProjected, MaximumExtensionBytes
			),
		));
	}

	Ok(())
}

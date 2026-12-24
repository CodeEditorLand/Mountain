//! # LibraryMountain::Environment::Transport::StorageProvider::Quota::CheckMapQuota: leaf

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
use super::super::Validation::IsReservedKey::Fn as IsReservedKey;
use super::super::Validation::OwnerOfKey::Fn as OwnerOfKey;
use super::OwnerEncodedBytesInMap::Fn as OwnerEncodedBytesInMap;
use super::TotalEncodedBytesInMap::Fn as TotalEncodedBytesInMap;
use super::QuotaError::Fn as QuotaError;
/// Checks the scope and per-owner quotas for a complete plain map.
pub(in crate::Environment::Transport::StorageProvider) fn Fn(
	Map:&HashMap<String, Value>,

	ArgumentName:&str,
) -> Result<(), Error_Common::Enum> {
	let Total = TotalEncodedBytesInMap(Map);

	if Total > MaximumScopeBytes {
		return Err(QuotaError(
			ArgumentName,
			format!(
				"Storage quota exceeded: {} bytes exceeds the {} byte scope \
				 limit",
				Total, MaximumScopeBytes
			),
		));
	}

	let mut Owners = HashSet::new();

	for Key in Map.keys() {
		if !IsReservedKey(Key) {
			Owners.insert(OwnerOfKey(Key).to_string());
		}
	}

	for Owner in Owners {
		let Bytes = OwnerEncodedBytesInMap(Map, &Owner);

		if Bytes > MaximumExtensionBytes {
			return Err(QuotaError(
				ArgumentName,
				format!(
					"Extension storage quota exceeded for '{}': {} bytes \
					 exceeds the {} byte per-extension limit",
					Owner, Bytes, MaximumExtensionBytes
				),
			));
		}
	}

	Ok(())
}

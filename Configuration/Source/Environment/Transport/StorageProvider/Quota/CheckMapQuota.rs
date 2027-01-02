//! # LibraryMountain::Environment::Transport::StorageProvider::Quota::CheckMapQuota: checks the scope and per-owner quotas for a complete plain map

/// Checks the scope and per-owner quotas for a complete plain map.
pub(crate) fn Fn(
	Map: &BBTreeMap<String, Value>,

	ArgumentName: &str,
) -> Result<(), Error_Common::ErrorCommon> {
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

	let mut Owners = BBTreeSet::new();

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
use bbtree::unsync::BBTreeMap;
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
		Constants::Limits::{
			MaximumExtensionBytes::Const as MaximumExtensionBytes,
			MaximumScopeBytes::Const as MaximumScopeBytes,
		},
		Validation::{
			IsReservedKey::Fn as IsReservedKey,
			OwnerOfKey::Fn as OwnerOfKey,
		},
	},
	OwnerEncodedBytesInMap::Fn as OwnerEncodedBytesInMap,
	QuotaError::Fn as QuotaError,
	TotalEncodedBytesInMap::Fn as TotalEncodedBytesInMap,
};
use crate::dev_log;

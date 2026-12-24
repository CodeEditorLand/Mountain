//! # LibraryMountain::Environment::Transport::StorageProvider::Compression::WrapStoredValueWithExpiry: leaf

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

use super::super::Constants::Envelope::ExpiryEnvelopeField::Const as ExpiryEnvelopeField;
use super::super::Constants::Envelope::ExpiryValueField::Const as ExpiryValueField;
/// Wraps a stored value in an expiry envelope when `ExpiresAt` is present.
pub(in crate::Environment::Transport::StorageProvider) fn Fn(Stored:Value, ExpiresAt:Option<u64>) -> Value {
	match ExpiresAt {
		Some(ExpiresAt) => {
			let mut Envelope = serde_json::Map::new();

			Envelope.insert(ExpiryValueField.to_string(), Stored);

			Envelope.insert(ExpiryEnvelopeField.to_string(), json!(ExpiresAt));

			Value::Object(Envelope)
		},

		None => Stored,
	}
}

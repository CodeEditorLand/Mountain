//! # LibraryMountain::Environment::Transport::StorageProvider::Test: tests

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
use super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

use super::Constants::Limits::MaximumScopeBytes::Const as MaximumScopeBytes;
use super::Constants::Envelope::EncryptedEnvelopeField::Const as EncryptedEnvelopeField;
use super::Compression::EncodedSize::Fn as EncodedSize;
use super::Validation::IsSensitiveKey::Fn as IsSensitiveKey;
use super::Quota::TotalEncodedBytes::Fn as TotalEncodedBytes;
use super::Sealing::SealStorageValue::Fn as SealStorageValue;
use super::Sealing::OpenStorageValue::Fn as OpenStorageValue;


	use super::*;

	/// Sensitive-key markers are case-insensitive and conservative.
	#[test]
	fn sensitive_keys_are_detected_case_insensitively() {
		for Key in [
			"api_key",
			"API-KEY",
			"password",
			"userToken",
			"private_key",
			"authorization",
		] {
			assert!(IsSensitiveKey(Key), "{Key}");
		}

		for Key in ["theme", "editor.fontSize", "workspace.name"] {
			assert!(!IsSensitiveKey(Key), "{Key}");
		}
	}

	/// Encoded size counts the JSON bytes and the scope total includes keys.
	#[test]
	fn encoded_size_counts_json_bytes() {
		assert_eq!(EncodedSize(&json!("abc")), 5);

		assert_eq!(EncodedSize(&json!(1)), 1);

		let mut Map = BBTreeMap::new();

		let _ = Map.insert("k".to_string(), json!("v"));

		assert_eq!(TotalEncodedBytes(&Map), 1 + 3);

		assert_eq!(MaximumScopeBytes, 64 * 1024 * 1024);
	}

	/// A sensitive value seals into the envelope and opens back to the plain
	/// value; a non-sensitive value stays plain.
	#[tokio::test]
	async fn sensitive_value_round_trips_through_the_envelope() {
		let Plain = json!({ "token": "s3cret" });

		let Sealed = SealStorageValue("api_key", Plain.clone()).await;

		assert!(
			Sealed.get(EncryptedEnvelopeField).is_some(),
			"a sensitive value must seal: {Sealed}"
		);

		assert_eq!(
			OpenStorageValue("api_key", &Sealed).await,
			Some(Plain),
			"the sealed value must open back to the plain value"
		);

		let Open = json!("plain");

		assert_eq!(SealStorageValue("theme", Open.clone()).await, Open);

		assert_eq!(OpenStorageValue("theme", &Open).await, Some(Open));
	}

	/// A tampered envelope is omitted rather than returned as ciphertext.
	#[tokio::test]
	async fn unopenable_envelope_is_omitted() {
		let Tampered = json!({ "$land.encrypted": "not-a-valid-ciphertext" });

		assert_eq!(OpenStorageValue("api_key", &Tampered).await, None);
	}

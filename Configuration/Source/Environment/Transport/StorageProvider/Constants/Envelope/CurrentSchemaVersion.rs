//! # LibraryMountain::Environment::Transport::StorageProvider::Constants::Envelope::CurrentSchemaVersion: leaf

/// Current on-disk schema version. Version 1 was the plain map without a
/// version marker; version 2 adds the marker and compressed large values.
///
/// The version number is declared once by the `ui-state` schema in
/// `Hosted::Persistence::Schema_Registry`; value compression remains this
/// provider's domain policy.
pub(crate) const Const:u64 =
	Hosted::Persistence::Schema_Registry::UI_State_Version as u64;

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

use crate::{
	Environment::{MountainEnvironment::MountainEnvironment, Utility},
	dev_log,
};

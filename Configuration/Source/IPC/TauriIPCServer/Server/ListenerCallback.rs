//! # LibraryMountain::IPC::TauriIPCServer::Server::ListenerCallback: callback invoked with a message payload for one channel

/// Callback invoked with a message payload for one channel.
///
/// Without `ReactorTauriFanout` the callback owns its `serde_json::Value`
/// payload and is stored as a boxed closure. Under `ReactorTauriFanout` the
/// payload is shared across listeners as `Arc<serde_json::Value>` and the
/// callback is stored as an `Arc`, so a dispatch can copy the callback handles
/// under the listener read latch and invoke them after releasing it.
#[cfg(not(feature = "ReactorTauriFanout"))]
pub(in crate::IPC::TauriIPCServer) type ServerListenerCallbackType =
	Box<dyn Fn(serde_json::Value) -> Result<(), String> + Send + Sync>;

/// Callback invoked with a shared message payload for one channel.
#[cfg(feature = "ReactorTauriFanout")]
pub(in crate::IPC::TauriIPCServer) type ServerListenerCallbackType =
	Arc<dyn Fn(Arc<serde_json::Value>) -> Result<(), String> + Send + Sync>;

use std::{
	io::{Read, Write},
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicBool, AtomicU64, Ordering},
	},
	time::Duration,
};

use base64::{Engine, engine::general_purpose};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use ring::{
	aead::{self, AES_256_GCM, LessSafeKey, UnboundKey},
	hmac,
	rand::{SecureRandom, SystemRandom},
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tokio::{
	sync::{Mutex as AsyncMutex, RwLock, Semaphore},
	time::timeout,
};

use crate::{
	IPC::TauriIPCServer::Server::ListenerCallback::ServerListenerCallbackType as ListenerCallback,
	dev_log,
};

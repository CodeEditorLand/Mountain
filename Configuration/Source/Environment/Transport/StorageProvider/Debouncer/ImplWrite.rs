//! # LibraryMountain::Environment::Transport::StorageProvider::Debouncer::ImplWrite: `Write` for `CountingWriter`

impl std::io::Write for CountingWriter {
	fn write(&mut self, Buffer: &[u8]) -> std::io::Result<usize> {
		self.0 += Buffer.len();

		Ok(Buffer.len())
	}

	fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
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
	super::super::super::super::{
		MountainEnvironment::MountainEnvironment,
		Utility,
	},
	CountingWriter::DebouncerCountingWriter as CountingWriter,
};
use crate::dev_log;

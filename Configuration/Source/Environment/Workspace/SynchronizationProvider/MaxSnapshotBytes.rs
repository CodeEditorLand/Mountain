//! # LibraryMountain::Environment::Workspace::SynchronizationProvider::MaxSnapshotBytes: const

/// Maximum size of a serialised sync envelope written by `PushUserData`.
/// Larger payloads are refused rather than written to disk unbounded.
pub(crate) const Const:usize = 16 * 1024 * 1024;

use std::path::PathBuf;

use Common::{
	Error::Common as Error_Common,
	Synchronization,
	Synchronization::ProjectSynchronization as _,
};

use async_trait::async_trait;

use serde_json::{Value, json};

use super::super::super::MountainEnvironment::MountainEnvironment;

use crate::dev_log;

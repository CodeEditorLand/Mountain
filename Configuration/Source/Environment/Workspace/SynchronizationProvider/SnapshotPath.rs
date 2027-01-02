//! # LibraryMountain::Environment::Workspace::SynchronizationProvider::SnapshotPath: persistence schema identifier for the sync user-data record

/// Persistence schema identifier for the sync user-data record.
pub(crate) const Schema: &str = "sync-userdata";

/// The sync directory and the one snapshot file inside it.
///
/// The file is a typed versioned record owned by `Hosted::Persistence`
/// (schema `sync-userdata`); the legacy `{ data, updatedAt }` envelope
/// migrates on read.
pub(crate) fn Fn() -> PathBuf {
	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
		.join("sync")
		.join("userdata.json")
}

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

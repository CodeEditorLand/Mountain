//! # LibraryMountain::Environment::Workspace::SynchronizationProvider::SnapshotPath: fn

/// The sync directory and the one snapshot file inside it.
pub(crate) fn Fn() -> PathBuf {

	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
		.join("sync")
		.join("userdata.json")
}

use std::path::PathBuf;

use Common::{
	Error::Common as Error_Common,
	Synchronization,
	Synchronization::Trait as _,
};

use async_trait::async_trait;

use serde_json::{Value, json};

use super::super::super::MountainEnvironment::MountainEnvironment;

use crate::dev_log;

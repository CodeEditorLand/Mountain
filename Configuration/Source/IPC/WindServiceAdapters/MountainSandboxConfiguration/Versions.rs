//! # LibraryMountain::IPC::WindServiceAdapters::MountainSandboxConfiguration::Versions: component version strings for the host and embedded runtime

/// Component version strings for the host and embedded runtime.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(in crate::IPC::WindServiceAdapters) struct MountainSandboxConfigurationVersions
{
	/// Mountain version string.
	pub mountain: String,

	/// Electron version string.
	pub electron: String,

	/// Chromium version string.
	pub chrome: String,

	/// Node.js version string.
	pub node: String,
}

use serde::{Deserialize, Serialize};

use crate::IPC::WindServiceAdapters::MountainSandboxConfiguration::Versions::MountainSandboxConfigurationVersions as Versions;

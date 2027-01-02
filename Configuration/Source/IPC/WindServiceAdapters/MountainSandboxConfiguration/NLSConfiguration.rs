//! # LibraryMountain::IPC::WindServiceAdapters::MountainSandboxConfiguration::NLSConfiguration: natural-language support configuration

/// Natural-language support configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(in crate::IPC::WindServiceAdapters) struct MountainSandboxConfigurationNLSConfiguration
{
	/// Localized message table.
	pub messages: BBTreeMap<String, String>,

	/// Selected language code.
	pub language: String,

	/// Available language code to display name map.
	pub available_languages: BBTreeMap<String, String>,
}

use serde::{Deserialize, Serialize};

use crate::IPC::WindServiceAdapters::MountainSandboxConfiguration::NLSConfiguration::MountainSandboxConfigurationNLSConfiguration as NLSConfiguration;

use bbtree::unsync::BBTreeMap;


use std::collections::HashMap;


use serde::{Deserialize, Serialize};

use crate::IPC::WindServiceAdapters::MountainSandboxConfiguration::Versions::Struct as Versions;



/// Component version strings for the host and embedded runtime.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(in crate::IPC::WindServiceAdapters) struct Struct {
	/// Mountain version string.
	pub mountain:String,

	/// Electron version string.
	pub electron:String,

	/// Chromium version string.
	pub chrome:String,

	/// Node.js version string.
	pub node:String,
}




/// Product identity and packaging flags.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(in crate::IPC::WindServiceAdapters) struct Struct {
	/// Short product name.
	pub name_short:String,

	/// Long product name.
	pub name_long:String,

	/// Application name.
	pub application_name:String,

	/// Embedder identifier.
	pub embedder_identifier:String,

	/// Whether the application is packaged.
	pub is_packaged:bool,
}

use std::collections::HashMap;


use serde::{Deserialize, Serialize};

use crate::IPC::WindServiceAdapters::MountainSandboxConfiguration::ProductConfiguration::Struct as ProductConfiguration;
